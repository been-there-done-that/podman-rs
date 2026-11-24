//! Client behaviour checked against a fake Podman service.

use std::sync::{Arc, Mutex};

use futures_util::StreamExt;

use crate::{
    Error, LogFormat, LogSource, LogsOptions, StateChange,
    test_server::{FakeServer, Reply},
};

/// A fake service with two containers. The libpod logs endpoint frames output
/// for both, TTY or not, so each log body is framed. Any other request,
/// including an inspect, is an error: the default log read must not need one.
fn log_server(
    tty_logs: &'static [u8],
    plain_logs: &'static [u8],
) -> impl Fn(&crate::test_server::Request) -> Reply + Send + Sync + 'static {
    move |request| {
        let path = request.target.split('?').next().unwrap_or_default();
        match path {
            "/v5.0.0/libpod/containers/tty/logs" => Reply::new(200, tty_logs),
            "/v5.0.0/libpod/containers/plain/logs" => Reply::new(200, plain_logs),
            other => Reply::new(404, format!("{{\"message\":\"unexpected {other}\"}}")),
        }
    }
}

fn frame(stream_id: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = vec![stream_id, 0, 0, 0];
    bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

#[tokio::test]
async fn tty_container_logs_are_framed_on_the_libpod_endpoint() {
    let mut body = frame(1, b"prs-hello\r\n");
    body.extend(frame(2, b"warn\r\n"));
    let leaked: &'static [u8] = Box::leak(body.into_boxed_slice());
    let server = FakeServer::start(log_server(leaked, b"")).await;
    let entries: Vec<_> = server
        .client()
        .containers()
        .logs("tty", &LogsOptions::default())
        .await
        .unwrap()
        .collect()
        .await;
    let entries: Vec<_> = entries.into_iter().collect::<Result<_, _>>().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].source, LogSource::Stdout);
    assert_eq!(entries[0].data, "prs-hello\r\n");
    assert_eq!(entries[1].source, LogSource::Stderr);
}

#[tokio::test]
async fn multiplexed_logs_split_stdout_and_stderr() {
    let mut body = frame(1, b"out\n");
    body.extend(frame(2, b"err\n"));
    let leaked: &'static [u8] = Box::leak(body.into_boxed_slice());
    let server = FakeServer::start(log_server(b"", leaked)).await;
    let entries: Vec<_> = server
        .client()
        .containers()
        .logs("plain", &LogsOptions::default())
        .await
        .unwrap()
        .collect()
        .await;
    let entries: Vec<_> = entries.into_iter().collect::<Result<_, _>>().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].source, LogSource::Stdout);
    assert_eq!(entries[1].source, LogSource::Stderr);
    assert_eq!(entries[1].data, "err\n");
}

#[tokio::test]
async fn explicit_format_skips_the_inspect_request() {
    // Raw output is returned unparsed.
    let server = FakeServer::start(|request| {
        if request
            .target
            .starts_with("/v5.0.0/libpod/containers/unknown/logs")
        {
            Reply::new(200, "raw text")
        } else {
            Reply::new(404, r#"{"message":"no such container"}"#)
        }
    })
    .await;
    let options = LogsOptions {
        format: LogFormat::Raw,
        ..LogsOptions::default()
    };
    let text: Vec<u8> = server
        .client()
        .containers()
        .logs("unknown", &options)
        .await
        .unwrap()
        .map(|entry| entry.unwrap().data.to_vec())
        .concat()
        .await;
    assert_eq!(text, b"raw text");
}

#[tokio::test]
async fn stats_uses_the_all_containers_endpoint() {
    let server = FakeServer::start(|request| {
        assert_eq!(
            request.target,
            "/v5.0.0/libpod/containers/stats?containers=web&stream=true"
        );
        Reply::new(
            200,
            r#"{"Stats":[{"ContainerID":"abc","Name":"web","MemUsage":4096,"CPU":0.5}]}"#,
        )
    })
    .await;
    let samples: Vec<_> = server
        .client()
        .containers()
        .stats("web")
        .await
        .unwrap()
        .collect()
        .await;
    let sample = samples.into_iter().next().unwrap().unwrap();
    assert_eq!(sample.name.as_deref(), Some("web"));
    assert_eq!(sample.mem_usage, Some(4096));
    assert_eq!(sample.cpu, Some(0.5));
}

#[tokio::test]
async fn checkpoint_export_streams_the_archive_to_a_file() {
    let server = FakeServer::start(|request| {
        assert!(
            request
                .target
                .starts_with("/v5.0.0/libpod/containers/web/checkpoint?")
        );
        assert!(request.target.contains("export=true"), "{}", request.target);
        Reply::new(200, b"archive-bytes".to_vec())
    })
    .await;
    let path = server.path("export.tar");
    server
        .client()
        .containers()
        .checkpoint_export_to_file("web", &crate::CheckpointOptions::default(), &path)
        .await
        .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"archive-bytes");
}

#[tokio::test]
async fn restore_import_sends_the_file_as_a_chunked_body() {
    let received = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&received);
    let server = FakeServer::start(move |request| {
        assert_eq!(request.method, "POST");
        // The new name travels in the query, and import=true comes last.
        assert!(
            request.target.contains("?name=web&") && request.target.ends_with("import=true"),
            "{}",
            request.target
        );
        sink.lock().unwrap().extend_from_slice(&request.body);
        Reply::new(200, r#"{"Id":"abc123","runtime_restore_duration":7}"#)
    })
    .await;
    // Larger than one read buffer, so the upload spans several chunks.
    let data: Vec<u8> = (0..200_000u32).map(|value| (value % 251) as u8).collect();
    let path = server.path("import.tar");
    std::fs::write(&path, &data).unwrap();

    let report = server
        .client()
        .containers()
        .restore_import_from_file("web", &crate::RestoreOptions::default(), &path)
        .await
        .unwrap();
    assert_eq!(report.id, "abc123");
    assert_eq!(*received.lock().unwrap(), data);
}

#[tokio::test]
async fn restore_import_rejects_a_conflicting_options_name() {
    let server = FakeServer::start(|_| Reply::new(500, "must not be called")).await;
    let options = crate::RestoreOptions::default().with_name("other");
    let stream = futures_util::stream::iter(Vec::<Result<bytes::Bytes, std::io::Error>>::new());
    let error = server
        .client()
        .containers()
        .restore_import("web", &options, stream)
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Protocol(_)), "{error:?}");
}

#[tokio::test]
async fn image_names_keep_slashes_and_tags_in_the_path() {
    let server = FakeServer::start(|request| {
        assert_eq!(
            request.target.split('?').next(),
            Some("/v5.0.0/libpod/images/docker.io/library/alpine:3.20")
        );
        Reply::new(200, r#"{"Untagged":["docker.io/library/alpine:3.20"]}"#)
    })
    .await;
    server
        .client()
        .images()
        .remove(
            "docker.io/library/alpine:3.20",
            &crate::ImageRemoveOptions::default(),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn pull_reports_in_stream_errors_as_error_items() {
    let server = FakeServer::start(|_| {
        Reply::new(
            200,
            "{\"stream\":\"Trying\"}\n{\"error\":\"manifest unknown\"}\n",
        )
    })
    .await;
    let items: Vec<_> = server
        .client()
        .images()
        .pull(
            "docker.io/library/nope:latest",
            &crate::PullOptions::default(),
        )
        .await
        .unwrap()
        .collect()
        .await;
    assert!(items[0].is_ok());
    assert!(matches!(&items[1], Err(Error::Stream(message)) if message == "manifest unknown"));
}

#[tokio::test]
async fn start_and_stop_treat_304_as_unchanged() {
    let server = FakeServer::start(|request| match request.target.as_str() {
        "/v5.0.0/libpod/containers/web/start" => Reply::new(304, ""),
        "/v5.0.0/libpod/containers/web/stop?timeout=1" => Reply::new(304, ""),
        "/v5.0.0/libpod/containers/fresh/start" => Reply::new(204, ""),
        "/v5.0.0/libpod/containers/fresh/stop?timeout=1" => Reply::new(204, ""),
        other => Reply::new(500, format!("unexpected {} {other}", request.method)),
    })
    .await;
    let client = server.client();
    assert_eq!(
        client.containers().start("web").await.unwrap(),
        StateChange::Unchanged
    );
    assert_eq!(
        client.containers().stop("web", Some(1)).await.unwrap(),
        StateChange::Unchanged
    );
    assert_eq!(
        client.containers().start("fresh").await.unwrap(),
        StateChange::Changed
    );
    assert_eq!(
        client.containers().stop("fresh", Some(1)).await.unwrap(),
        StateChange::Changed
    );
}

#[tokio::test]
async fn start_error_keeps_api_message_and_cause() {
    let server = FakeServer::start(|_| {
        Reply::new(
            404,
            r#"{"cause":"no such container","message":"no container with name or ID \"gone\" found","response":404}"#,
        )
    })
    .await;
    let error = server
        .client()
        .containers()
        .start("gone")
        .await
        .unwrap_err();
    assert_eq!(error.status(), Some(404));
    assert!(error.message().contains("gone"), "{error}");
}

#[tokio::test]
async fn empty_body_on_a_json_endpoint_is_a_protocol_error() {
    let server = FakeServer::start(|_| Reply::new(204, "")).await;
    let error = server
        .client()
        .containers()
        .inspect("web")
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Protocol(_)), "{error:?}");
}

#[tokio::test]
async fn no_content_is_success_for_empty_endpoints() {
    let server = FakeServer::start(|request| {
        assert_eq!(request.method, "DELETE");
        Reply::new(204, "")
    })
    .await;
    server
        .client()
        .volumes()
        .remove("data", &crate::VolumeRemoveOptions::default())
        .await
        .unwrap();
}

#[tokio::test]
async fn connect_failure_is_a_connection_error() {
    let client = crate::Podman::unix("/nonexistent/podman-rs-test.sock");
    let error = client.system().ping().await.unwrap_err();
    assert!(matches!(error, Error::Connection(_)), "{error:?}");
    assert!(error.to_string().contains("podman-rs-test.sock"), "{error}");
}
