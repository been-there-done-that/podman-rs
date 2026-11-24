use std::io;

use hyper::{StatusCode, http::HeaderValue};

/// Errors returned by the client.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Podman answered with an error status. The text from its JSON body is
    /// kept in `message`, and the HTTP status in `status`.
    #[error("Podman API error (HTTP {status}): {message}")]
    Api {
        status: u16,
        message: String,
        cause: Option<String>,
    },
    #[error("cannot connect to Podman: {0}")]
    Connection(String),
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("invalid response: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("invalid header value: {0}")]
    Header(#[from] hyper::http::header::InvalidHeaderValue),
    #[error("{0}")]
    Protocol(String),
}

impl Error {
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Api { message, .. } => message,
            _ => "",
        }
    }

    pub(crate) fn from_response(status: StatusCode, body: &[u8]) -> Self {
        let text = String::from_utf8_lossy(body).trim().to_owned();
        let (message, cause) = serde_json::from_slice::<ApiBody>(body)
            .ok()
            .map(|body| {
                let message = body.message.or(body.error).unwrap_or_else(|| text.clone());
                (message, body.cause)
            })
            .unwrap_or((text, None));
        Self::Api {
            status: status.as_u16(),
            message,
            cause,
        }
    }
}

#[derive(serde::Deserialize)]
struct ApiBody {
    message: Option<String>,
    error: Option<String>,
    cause: Option<String>,
}

pub(crate) fn header_value(value: &str) -> Result<HeaderValue, Error> {
    Ok(HeaderValue::from_str(value)?)
}
