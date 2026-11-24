use std::path::{Path, PathBuf};

use bytes::Bytes;
use futures_util::TryStreamExt;
use http_body_util::{BodyExt, Full, StreamBody};
use hyper::{
    Method, Response, StatusCode,
    body::{Body, Frame, Incoming},
    client::conn::http1,
    http::{HeaderName, Request},
};
use hyper_util::rt::TokioIo;
use tokio::net::UnixStream;

use crate::{
    Error,
    api::StateChange,
    error::header_value,
    uri::{Query, uri},
};

/// A client for the native (libpod) API of a local Podman service.
///
/// The client is cheap to clone. Every request opens a new connection to the
/// Unix socket and closes it when the response has been read (or, for streams,
/// when the stream is dropped). There is no connection pool, so a burst of
/// requests makes a burst of socket connections.
#[derive(Clone, Debug)]
pub struct Podman {
    socket: PathBuf,
    api_version: String,
}

impl Podman {
    /// Creates a client for the Unix socket at `path`, using API version
    /// `v5.0.0`. Nothing is connected until a request is made.
    pub fn unix(path: impl AsRef<Path>) -> Self {
        Self {
            socket: path.as_ref().to_owned(),
            api_version: "v5.0.0".to_owned(),
        }
    }

    /// Uses another API version in request paths, for example `v4.9.0`.
    pub fn with_api_version(mut self, version: impl Into<String>) -> Self {
        self.api_version = version.into();
        self
    }

    /// The API version used in request paths.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// The Unix socket this client connects to.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// System-wide endpoints: ping, version and info.
    pub fn system(&self) -> crate::api::System<'_> {
        crate::api::System { client: self }
    }

    /// Container endpoints.
    pub fn containers(&self) -> crate::api::Containers<'_> {
        crate::api::Containers { client: self }
    }

    /// Image endpoints.
    pub fn images(&self) -> crate::api::Images<'_> {
        crate::api::Images { client: self }
    }

    /// Volume endpoints.
    pub fn volumes(&self) -> crate::api::Volumes<'_> {
        crate::api::Volumes { client: self }
    }

    /// Network endpoints.
    pub fn networks(&self) -> crate::api::Networks<'_> {
        crate::api::Networks { client: self }
    }

    pub(crate) fn path(&self, path: &str, query: &Query) -> String {
        uri(&self.api_version, path, query)
    }

    /// Sends a request and returns the response whatever its status. Only
    /// transport failures are errors here.
    pub(crate) async fn send_status<B>(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        headers: Vec<(HeaderName, String)>,
        body: B,
    ) -> Result<Response<Incoming>, Error>
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let stream = UnixStream::connect(&self.socket).await.map_err(|error| {
            Error::Connection(format!("cannot open {}: {error}", self.socket.display()))
        })?;
        let (mut sender, connection) = http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|error| Error::Connection(error.to_string()))?;
        tokio::spawn(async move {
            let _ = connection.await;
        });

        let mut request = Request::builder()
            .method(method)
            .uri(self.path(path, query))
            .header(hyper::header::HOST, "d")
            .body(body)
            .map_err(|error| Error::Protocol(error.to_string()))?;
        for (name, value) in headers {
            request.headers_mut().insert(name, header_value(&value)?);
        }
        sender
            .send_request(request)
            .await
            .map_err(|error| Error::Connection(error.to_string()))
    }

    /// Sends a request. A non-2xx status becomes [`Error::Api`], with the
    /// message taken from Podman's JSON error body.
    pub(crate) async fn send<B>(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        headers: Vec<(HeaderName, String)>,
        body: B,
    ) -> Result<Response<Incoming>, Error>
    where
        B: Body<Data = Bytes> + Send + 'static,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let response = self.send_status(method, path, query, headers, body).await?;
        if response.status().is_success() {
            Ok(response)
        } else {
            let status = response.status();
            let body = collect(response.into_body()).await?;
            Err(Error::from_response(status, &body))
        }
    }

    /// Sends a request whose answer is either a change of state or a
    /// `304 Not Modified` that means the container was already in the
    /// requested state. Both are returned as `Ok`.
    pub(crate) async fn state_change(
        &self,
        path: &str,
        query: &Query,
    ) -> Result<StateChange, Error> {
        let response = self
            .send_status(
                Method::POST,
                path,
                query,
                Vec::new(),
                Full::new(Bytes::new()),
            )
            .await?;
        let status = response.status();
        let body = collect(response.into_body()).await?;
        match status {
            StatusCode::NOT_MODIFIED => Ok(StateChange::Unchanged),
            status if status.is_success() => Ok(StateChange::Changed),
            status => Err(Error::from_response(status, &body)),
        }
    }

    /// Sends a request and discards the body. Use for endpoints that answer
    /// `204 No Content` or any other empty success.
    pub(crate) async fn empty(
        &self,
        method: Method,
        path: &str,
        query: &Query,
    ) -> Result<(), Error> {
        let response = self
            .send(method, path, query, Vec::new(), Full::new(Bytes::new()))
            .await?;
        collect(response.into_body()).await?;
        Ok(())
    }

    /// Sends a request and decodes a JSON response. An empty body is a
    /// protocol error here; endpoints that answer with no body must use
    /// [`Podman::empty`] instead.
    pub(crate) async fn json<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        body: Option<&impl serde::Serialize>,
    ) -> Result<T, Error> {
        let (content, payload) = match body {
            Some(body) => ("application/json", Bytes::from(serde_json::to_vec(body)?)),
            None => ("application/octet-stream", Bytes::new()),
        };
        let response = self
            .send(
                method,
                path,
                query,
                vec![(hyper::header::CONTENT_TYPE, content.to_owned())],
                Full::new(payload),
            )
            .await?;
        let status = response.status();
        let body = collect(response.into_body()).await?;
        decode_json(status, &body)
    }

    /// Sends a request with an empty body and returns the whole response body.
    pub(crate) async fn raw_body(
        &self,
        method: Method,
        path: &str,
        query: &Query,
    ) -> Result<Bytes, Error> {
        let response = self
            .send(method, path, query, Vec::new(), Full::new(Bytes::new()))
            .await?;
        collect(response.into_body()).await
    }

    /// Sends a request and returns the response body as a stream. The
    /// response is not read until the caller polls the stream.
    pub(crate) async fn byte_stream(
        &self,
        method: Method,
        path: &str,
        query: &Query,
    ) -> Result<Incoming, Error> {
        let response = self
            .send(method, path, query, Vec::new(), Full::new(Bytes::new()))
            .await?;
        Ok(response.into_body())
    }

    /// Sends a request whose body is produced by `stream` and decodes a JSON
    /// response.
    pub(crate) async fn send_stream<T, S, E>(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        content_type: &str,
        stream: S,
    ) -> Result<T, Error>
    where
        T: serde::de::DeserializeOwned,
        S: futures_core::Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let frames = stream.map_ok(Frame::data);
        let body = StreamBody::new(frames);
        let response = self
            .send(
                method,
                path,
                query,
                vec![(hyper::header::CONTENT_TYPE, content_type.to_owned())],
                body,
            )
            .await?;
        let status = response.status();
        let body = collect(response.into_body()).await?;
        decode_json(status, &body)
    }
}

fn decode_json<T: serde::de::DeserializeOwned>(
    status: StatusCode,
    body: &[u8],
) -> Result<T, Error> {
    if body.iter().all(u8::is_ascii_whitespace) {
        return Err(Error::Protocol(format!(
            "HTTP {status} response has no JSON body"
        )));
    }
    serde_json::from_slice(body).map_err(Error::from)
}

pub(crate) async fn collect(body: Incoming) -> Result<Bytes, Error> {
    body.collect()
        .await
        .map(http_body_util::Collected::to_bytes)
        .map_err(|error| Error::Connection(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_json_body_is_a_protocol_error() {
        let result: Result<Vec<String>, Error> = decode_json(StatusCode::NO_CONTENT, b"");
        match result {
            Err(Error::Protocol(message)) => assert!(message.contains("204"), "{message}"),
            other => panic!("unexpected result {other:?}"),
        }
    }

    #[test]
    fn decodes_json_body() {
        let value: Vec<String> = decode_json(StatusCode::OK, b"[\"a\"]\n").unwrap();
        assert_eq!(value, ["a"]);
    }
}
