//! Client behaviour checked against a fake Podman service.

use crate::{
    Error, StateChange,
    test_server::{FakeServer, Reply},
};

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
        .remove("data", false)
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
