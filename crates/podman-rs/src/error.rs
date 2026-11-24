use std::error::Error as StdError;
use std::io;

use hyper::StatusCode;

type BoxError = Box<dyn StdError + Send + Sync + 'static>;

/// Errors returned by the client.
///
/// The enum is `#[non_exhaustive]`, so match it with a wildcard arm.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Podman answered with an error status. The text from its JSON body is
    /// kept in `message`, the optional `cause` field in `cause`, and the HTTP
    /// status in `status`.
    #[error("Podman API error (HTTP {status}): {message}")]
    Api {
        status: u16,
        message: String,
        cause: Option<String>,
    },
    /// The HTTP exchange with the socket failed: the socket could not be
    /// opened, the connection broke, or a response body could not be read.
    #[error("connection to Podman failed: {0}")]
    Connection(String),
    /// A local file could not be read or written, for example a checkpoint
    /// archive.
    #[error("I/O error: {0}")]
    Io(#[source] io::Error),
    /// A JSON document from Podman did not have the expected shape.
    #[error("invalid JSON from Podman: {0}")]
    Decode(#[source] BoxError),
    /// Podman sent something the client cannot interpret, such as a missing
    /// body where one was required, or a malformed log frame.
    #[error("protocol error: {0}")]
    Protocol(String),
    /// Podman reported a failure inside a response that otherwise succeeded,
    /// for example a failed image pull.
    #[error("Podman reported an error in its response stream: {0}")]
    Stream(String),
}

impl Error {
    /// The HTTP status of an [`Error::Api`] error.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Api { status, .. } => Some(*status),
            _ => None,
        }
    }

    /// The message of an [`Error::Api`] error. Other variants return an empty
    /// string; use the `Display` output for a full description.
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

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Decode(Box::new(error))
    }
}

#[derive(serde::Deserialize)]
struct ApiBody {
    message: Option<String>,
    error: Option<String>,
    cause: Option<String>,
}

pub(crate) fn header_value(value: &str) -> Result<hyper::http::HeaderValue, Error> {
    hyper::http::HeaderValue::from_str(value)
        .map_err(|error| Error::Protocol(format!("invalid header value: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_message_and_cause_from_json_body() {
        let body = br#"{"cause":"no such container","message":"no container with name or ID \"x\" found","response":404}"#;
        let error = Error::from_response(StatusCode::NOT_FOUND, body);
        assert_eq!(error.status(), Some(404));
        assert_eq!(error.message(), "no container with name or ID \"x\" found");
        match error {
            Error::Api { cause, .. } => assert_eq!(cause.as_deref(), Some("no such container")),
            other => panic!("unexpected error {other:?}"),
        }
    }

    #[test]
    fn falls_back_to_error_field_then_plain_text() {
        let error = Error::from_response(StatusCode::INTERNAL_SERVER_ERROR, br#"{"error":"boom"}"#);
        assert_eq!(error.message(), "boom");
        let error = Error::from_response(StatusCode::BAD_REQUEST, b"  plain text\n");
        assert_eq!(error.message(), "plain text");
        assert_eq!(error.status(), Some(400));
    }

    #[test]
    fn non_api_errors_have_no_status() {
        let error = Error::Connection("refused".to_owned());
        assert_eq!(error.status(), None);
        assert_eq!(error.message(), "");
        assert_eq!(error.to_string(), "connection to Podman failed: refused");
    }
}
