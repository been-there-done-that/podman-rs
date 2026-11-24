//! Client behaviour checked against a fake Podman service.

use futures_util::StreamExt;

use crate::{
    Error, LogFormat, LogSource, LogsOptions, StateChange,
    test_server::{FakeServer, Reply},
};

/// A fake service where container `tty` has a terminal and `plain` does not.
/// Log requests are answered with the bytes given for each container.
fn log_server(
    tty_logs: &'static [u8],
    plain_logs: &'static [u8],
) -> impl Fn(&crate::test_server::Request) -> Reply + Send + Sync + 'static {
    move |request| {
        let path = request.target.split('?').next().unwrap_or_default();
        match path {
            "/v5.0.0/libpod/containers/tty/json" => Reply::new(200, r#"{"Config":{"Tty":true}}"#),
            "/v5.0.0/libpod/containers/plain/json" => {
                Reply::new(200, r#"{"Config":{"Tty":false}}"#)
            }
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
async fn auto_format_reads_tty_logs_raw() {
    let server = FakeServer::start(log_server(b"prs-hello\r\n", b"")).await;
    let entries: Vec<_> = server
        .client()
        .containers()
        .logs("tty", &LogsOptions::default())
        .await
        .unwrap()
        .collect()
        .await;
    let entries: Vec<_> = entries.into_iter().collect::<Result<_, _>>().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].source, LogSource::Stdout);
    assert_eq!(entries[0].data, "prs-hello\r\n");
}

#[tokio::test]
async fn auto_format_demultiplexes_non_tty_logs() {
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
    // The server has no inspect route for "unknown", so Auto would fail.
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
