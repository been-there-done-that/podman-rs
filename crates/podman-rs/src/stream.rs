use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{Bytes, BytesMut};
use futures_core::Stream;
use futures_util::StreamExt;
use http_body_util::BodyDataStream;
use hyper::body::Incoming;

use crate::{Error, models::LibpodImagesPullReport};

type BoxedBytes = Pin<Box<dyn Stream<Item = Result<Bytes, Error>> + Send>>;

/// A stream of raw bytes from a Podman endpoint.
pub struct ByteStream {
    inner: BoxedBytes,
}

impl ByteStream {
    pub(crate) fn new(stream: Incoming) -> Self {
        let stream = BodyDataStream::new(stream);
        Self {
            inner: Box::pin(stream.map(|item| item.map_err(|e| Error::Connection(e.to_string())))),
        }
    }

    /// Collects the whole stream into memory.
    pub async fn to_bytes(mut self) -> Result<Bytes, Error> {
        let mut result = BytesMut::new();
        while let Some(chunk) = self.next().await {
            result.extend_from_slice(&chunk?);
        }
        Ok(result.freeze())
    }
}

impl Stream for ByteStream {
    type Item = Result<Bytes, Error>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.inner.as_mut().poll_next(cx)
    }
}

/// Splits a byte stream into newline-delimited records.
pub(crate) struct Lines {
    inner: ByteStream,
    buffer: BytesMut,
    finished: bool,
}

impl Lines {
    pub(crate) fn new(stream: Incoming) -> Self {
        Self {
            inner: ByteStream::new(stream),
            buffer: BytesMut::new(),
            finished: false,
        }
    }
}

impl Stream for Lines {
    type Item = Result<Bytes, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(index) = this.buffer.iter().position(|byte| *byte == b'\n') {
                let line = this.buffer.split_to(index + 1);
                return Poll::Ready(Some(Ok(Bytes::copy_from_slice(&line[..line.len() - 1]))));
            }
            match Pin::new(&mut this.inner).poll_next(cx) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => return Poll::Ready(Some(Err(error))),
                Poll::Ready(None) => {
                    if this.finished {
                        return Poll::Ready(None);
                    }
                    this.finished = true;
                    if this.buffer.is_empty() {
                        return Poll::Ready(None);
                    }
                    let line = std::mem::take(&mut this.buffer);
                    return Poll::Ready(Some(Ok(line.freeze())));
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// The source of a demultiplexed container log record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogSource {
    Stdin,
    Stdout,
    Stderr,
    System,
    Other(u8),
}

/// One record returned by [`LogStream`].
#[derive(Clone, Debug)]
pub struct LogEntry {
    pub source: LogSource,
    pub data: Bytes,
}

/// Demultiplexed container logs. Podman prefixes each record with an eight
/// byte header when the container has no terminal.
pub struct LogStream {
    inner: ByteStream,
    buffer: BytesMut,
    raw: bool,
    finished: bool,
}

impl LogStream {
    pub(crate) fn new(stream: Incoming, raw: bool) -> Self {
        Self {
            inner: ByteStream::new(stream),
            buffer: BytesMut::new(),
            raw,
            finished: false,
        }
    }
}

impl Stream for LogStream {
    type Item = Result<LogEntry, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if !this.buffer.is_empty() {
                if this.raw {
                    let data = std::mem::take(&mut this.buffer);
                    return Poll::Ready(Some(Ok(LogEntry {
                        source: LogSource::Stdout,
                        data: data.freeze(),
                    })));
                }
                if this.buffer.len() < 8 {
                    // Wait for more data below.
                } else {
                    if this.buffer[1..4] != [0, 0, 0] {
                        return Poll::Ready(Some(Err(Error::Protocol(
                            "invalid container log frame header".to_owned(),
                        ))));
                    }
                    let length = u32::from_be_bytes([
                        this.buffer[4],
                        this.buffer[5],
                        this.buffer[6],
                        this.buffer[7],
                    ]) as usize;
                    if this.buffer.len() >= 8 + length {
                        let frame = this.buffer.split_to(8 + length);
                        let source = match frame[0] {
                            0 => LogSource::Stdin,
                            1 => LogSource::Stdout,
                            2 => LogSource::Stderr,
                            3 => LogSource::System,
                            other => LogSource::Other(other),
                        };
                        return Poll::Ready(Some(Ok(LogEntry {
                            source,
                            data: Bytes::copy_from_slice(&frame[8..]),
                        })));
                    }
                }
            }
            match Pin::new(&mut this.inner).poll_next(cx) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => return Poll::Ready(Some(Err(error))),
                Poll::Ready(None) => {
                    if this.finished {
                        return Poll::Ready(None);
                    }
                    this.finished = true;
                    if this.buffer.is_empty() {
                        return Poll::Ready(None);
                    }
                    let data = std::mem::take(&mut this.buffer);
                    return Poll::Ready(Some(Ok(LogEntry {
                        source: LogSource::Stdout,
                        data: data.freeze(),
                    })));
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// Progress records from an image pull.
pub struct PullStream {
    lines: Lines,
}

impl PullStream {
    pub(crate) fn new(stream: Incoming) -> Self {
        Self {
            lines: Lines::new(stream),
        }
    }
}

impl Stream for PullStream {
    type Item = Result<LibpodImagesPullReport, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        match Pin::new(&mut this.lines).poll_next(cx) {
            Poll::Ready(Some(Ok(line))) => {
                Poll::Ready(Some(serde_json::from_slice(&line).map_err(Error::from)))
            }
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(error))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

/// Statistics samples from a container.
pub struct StatsStream {
    lines: Lines,
}

impl StatsStream {
    pub(crate) fn new(stream: Incoming) -> Self {
        Self {
            lines: Lines::new(stream),
        }
    }
}

impl Stream for StatsStream {
    type Item = Result<crate::models::StatsSample, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        match Pin::new(&mut this.lines).poll_next(cx) {
            Poll::Ready(Some(Ok(line))) => {
                Poll::Ready(Some(serde_json::from_slice(&line).map_err(Error::from)))
            }
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(error))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl LogStream {
    #[cfg(test)]
    fn new_raw_for_test(stream: ByteStream) -> Self {
        Self {
            inner: stream,
            buffer: BytesMut::new(),
            raw: false,
            finished: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn byte_stream(chunks: Vec<&[u8]>) -> ByteStream {
        let mut result = BytesMut::new();
        for chunk in chunks {
            result.extend_from_slice(chunk);
        }
        ByteStream {
            inner: Box::pin(futures_util::stream::iter(vec![Ok(result.freeze())])),
        }
    }

    #[tokio::test]
    async fn splits_log_frames_across_chunks() {
        let bytes = [
            1, 0, 0, 0, 0, 0, 0, 3, b'a', b'b', b'c', 2, 0, 0, 0, 0, 0, 0, 2, b'h', b'i',
        ];
        let mut stream = LogStream::new_raw_for_test(byte_stream(vec![&bytes[..5], &bytes[5..]]));
        let first = stream.next().await.unwrap().unwrap();
        assert_eq!(first.source, LogSource::Stdout);
        assert_eq!(first.data, "abc");
        let second = stream.next().await.unwrap().unwrap();
        assert_eq!(second.source, LogSource::Stderr);
        assert_eq!(second.data, "hi");
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn splits_newline_delimited_records() {
        let mut lines = Lines {
            inner: byte_stream(vec![b"one\ntw", b"o\nthree"]),
            buffer: BytesMut::new(),
            finished: false,
        };
        assert_eq!(lines.next().await.unwrap().unwrap(), "one");
        assert_eq!(lines.next().await.unwrap().unwrap(), "two");
        assert_eq!(lines.next().await.unwrap().unwrap(), "three");
        assert!(lines.next().await.is_none());
    }
}
