//! A fake Podman service on a Unix socket, for client tests that do not need a
//! real Podman. Each connection is answered by a closure and then closed.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;

use crate::Podman;

/// A request as received by the fake server, with a chunked body decoded.
#[derive(Debug)]
pub(crate) struct Request {
    pub(crate) method: String,
    /// The request target, including the query string.
    pub(crate) target: String,
    pub(crate) body: Vec<u8>,
}

/// A canned response with an exact `Content-Length`.
#[derive(Debug)]
pub(crate) struct Reply {
    pub(crate) status: u16,
    pub(crate) body: Vec<u8>,
}

impl Reply {
    pub(crate) fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status,
            body: body.into(),
        }
    }
}

type Handler = Arc<dyn Fn(&Request) -> Reply + Send + Sync>;

/// A fake Podman service that listens on a temporary Unix socket. The socket
/// directory and the listener task are removed when the server is dropped.
pub(crate) struct FakeServer {
    dir: PathBuf,
    socket: PathBuf,
    task: JoinHandle<()>,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

impl FakeServer {
    pub(crate) async fn start<F>(handler: F) -> Self
    where
        F: Fn(&Request) -> Reply + Send + Sync + 'static,
    {
        let dir = std::env::temp_dir().join(format!(
            "podman-rs-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&dir).expect("create test socket directory");
        let socket = dir.join("podman.sock");
        let listener = UnixListener::bind(&socket).expect("bind test socket");
        let handler: Handler = Arc::new(handler);
        let task = tokio::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else {
                    return;
                };
                let handler = Arc::clone(&handler);
                tokio::spawn(async move {
                    let _ = serve(stream, handler).await;
                });
            }
        });
        Self { dir, socket, task }
    }

    /// A client connected to this server.
    pub(crate) fn client(&self) -> Podman {
        Podman::unix(&self.socket)
    }

    /// A path inside this server's directory, for files the test writes.
    pub(crate) fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for FakeServer {
    fn drop(&mut self) {
        self.task.abort();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

async fn serve(mut stream: UnixStream, handler: Handler) -> std::io::Result<()> {
    let mut buffer = Vec::new();
    let head_end = loop {
        if let Some(index) = find(&buffer, b"\r\n\r\n") {
            break index;
        }
        if fill(&mut stream, &mut buffer).await? == 0 {
            return Ok(());
        }
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut rest = buffer.split_off(head_end + 4);
    buffer.clear();

    let mut lines = head.split("\r\n");
    let mut parts = lines.next().unwrap_or_default().split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let target = parts.next().unwrap_or_default().to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    let header = |name: &str| {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    };

    let body = if header("transfer-encoding") == Some("chunked") {
        read_chunked(&mut stream, &mut rest).await?
    } else {
        let length = header("content-length")
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        while rest.len() < length {
            if fill(&mut stream, &mut rest).await? == 0 {
                break;
            }
        }
        rest.truncate(length);
        rest
    };

    let reply = handler(&Request {
        method,
        target,
        body,
    });
    let mut response = format!(
        "HTTP/1.1 {} Test\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        reply.status,
        reply.body.len()
    )
    .into_bytes();
    response.extend_from_slice(&reply.body);
    stream.write_all(&response).await?;
    stream.shutdown().await
}

/// Decodes a `Transfer-Encoding: chunked` body. `pending` holds bytes already
/// read past the headers.
async fn read_chunked(stream: &mut UnixStream, pending: &mut Vec<u8>) -> std::io::Result<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let line_end = loop {
            if let Some(index) = find(pending, b"\r\n") {
                break index;
            }
            if fill(stream, pending).await? == 0 {
                return Ok(body);
            }
        };
        let size_text = String::from_utf8_lossy(&pending[..line_end]).into_owned();
        pending.drain(..line_end + 2);
        let size = usize::from_str_radix(size_text.trim(), 16).unwrap_or(0);
        if size == 0 {
            return Ok(body);
        }
        while pending.len() < size + 2 {
            if fill(stream, pending).await? == 0 {
                break;
            }
        }
        let take = size.min(pending.len());
        body.extend_from_slice(&pending[..take]);
        pending.drain(..(take + 2).min(pending.len()));
    }
}

async fn fill(stream: &mut UnixStream, buffer: &mut Vec<u8>) -> std::io::Result<usize> {
    let mut chunk = [0u8; 8192];
    let read = stream.read(&mut chunk).await?;
    buffer.extend_from_slice(&chunk[..read]);
    Ok(read)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}
