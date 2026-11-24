use std::path::{Path, PathBuf};

use bytes::Bytes;
use futures_util::TryStreamExt;
use http_body_util::{BodyExt, Full, StreamBody};
use hyper::{
    Method, Response,
    body::{Body, Frame, Incoming},
    client::conn::http1,
    http::{HeaderName, Request},
};
use hyper_util::rt::TokioIo;
use tokio::net::UnixStream;

use crate::{
    Error,
    error::header_value,
    uri::{Query, uri},
};

/// A client for the native (libpod) API of a local Podman service.
#[derive(Clone, Debug)]
pub struct Podman {
    socket: PathBuf,
    api_version: String,
}

impl Podman {
    /// Connects to the Unix socket at `path` using API version `v5.0.0`.
    pub fn unix(path: impl AsRef<Path>) -> Self {
        Self {
            socket: path.as_ref().to_owned(),
            api_version: "v5.0.0".to_owned(),
        }
    }

    /// Uses another API version, for example `v4.9.0`.
    pub fn with_api_version(mut self, version: impl Into<String>) -> Self {
        self.api_version = version.into();
        self
    }

    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    pub fn system(&self) -> crate::api::System<'_> {
        crate::api::System { client: self }
    }

    pub fn containers(&self) -> crate::api::Containers<'_> {
        crate::api::Containers { client: self }
    }

    pub fn images(&self) -> crate::api::Images<'_> {
        crate::api::Images { client: self }
    }

    pub fn volumes(&self) -> crate::api::Volumes<'_> {
        crate::api::Volumes { client: self }
    }

    pub fn networks(&self) -> crate::api::Networks<'_> {
        crate::api::Networks { client: self }
    }

    pub(crate) fn path(&self, path: &str, query: &Query) -> String {
        uri(&self.api_version, path, query)
    }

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
        let stream = UnixStream::connect(&self.socket).await?;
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
        let response = sender
            .send_request(request)
            .await
            .map_err(|error| Error::Connection(error.to_string()))?;
        if response.status().is_success() {
            Ok(response)
        } else {
            let status = response.status();
            let body = collect(response.into_body()).await?;
            Err(Error::from_response(status, &body))
        }
    }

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
        let body = collect(response.into_body()).await?;
        if body.is_empty() {
            serde_json::from_str("null").map_err(Error::from)
        } else {
            serde_json::from_slice(&body).map_err(Error::from)
        }
    }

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
        let body = collect(response.into_body()).await?;
        if body.is_empty() {
            return serde_json::from_str("null").map_err(Error::from);
        }
        serde_json::from_slice(&body).map_err(Error::from)
    }
}

pub(crate) async fn collect(body: Incoming) -> Result<Bytes, Error> {
    body.collect()
        .await
        .map(http_body_util::Collected::to_bytes)
        .map_err(|error| Error::Connection(error.to_string()))
}
