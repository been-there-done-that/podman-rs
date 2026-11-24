use std::collections::VecDeque;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{Bytes, BytesMut};
use futures_core::Stream;
use futures_util::StreamExt;
use http_body_util::BodyDataStream;
use hyper::body::Incoming;
use serde::Deserialize;

use crate::{
    Error,
    models::{ContainerStats, LibpodImagesPullReport},
};

type BoxedBytes = Pin<Box<dyn Stream<Item = Result<Bytes, Error>> + Send>>;

/// A stream of raw bytes from a Podman endpoint.
///
/// Each item is one chunk as it arrives from the socket; chunk boundaries have
/// no meaning. Use [`ByteStream::to_bytes`] to collect the whole body.
pub struct ByteStream {
    inner: BoxedBytes,
}

impl ByteStream {
    pub(crate) fn new(stream: Incoming) -> Self {
        let stream = BodyDataStream::new(stream);
        Self {
            inner: Box::pin(
                stream.map(|item| item.map_err(|error| Error::Connection(error.to_string()))),
            ),
        }
    }

    /// Collects the whole stream into memory. Prefer iterating over the stream
    /// for large bodies, such as checkpoint archives.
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

/// Splits a byte stream into newline-delimited records. Blank lines, which
/// Podman may send as keep-alives, are skipped.
struct Lines {
    inner: ByteStream,
    buffer: BytesMut,
    finished: bool,
}

impl Lines {
    fn new(stream: ByteStream) -> Self {
        Self {
            inner: stream,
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
                let line = &line[..line.len() - 1];
                if line.iter().all(u8::is_ascii_whitespace) {
                    continue;
                }
                return Poll::Ready(Some(Ok(Bytes::copy_from_slice(line))));
            }
            if this.finished {
                let rest = std::mem::take(&mut this.buffer);
                if rest.iter().all(u8::is_ascii_whitespace) {
                    return Poll::Ready(None);
                }
                return Poll::Ready(Some(Ok(rest.freeze())));
            }
            match Pin::new(&mut this.inner).poll_next(cx) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => return Poll::Ready(Some(Err(error))),
                Poll::Ready(None) => this.finished = true,
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// How the container's log output is framed.
///
/// Podman frames each record with an 8-byte header (stream id, three zero
/// bytes, big-endian length) when the container has no terminal. Containers
/// with a TTY send raw bytes instead.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LogFormat {
    /// Look up the container's TTY setting first, then choose [`Raw`] for a
    /// TTY container and [`Multiplexed`] otherwise. This costs one extra
    /// container inspect request.
    ///
    /// [`Raw`]: LogFormat::Raw
    /// [`Multiplexed`]: LogFormat::Multiplexed
    #[default]
    Auto,
    /// Records carry the 8-byte header, so stdout and stderr are told apart.
    /// Use this only for containers without a TTY.
    Multiplexed,
    /// Bytes arrive without headers. The whole output is reported as
    /// [`LogSource::Stdout`]. Use this for containers with a TTY.
    Raw,
}

/// The source of a demultiplexed container log record.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LogSource {
    /// Standard input (stream id 0).
    Stdin,
    /// Standard output (stream id 1), or any output of a raw (TTY) stream.
    Stdout,
    /// Standard error (stream id 2).
    Stderr,
    /// A message written by the container runtime (stream id 3).
    System,
    /// Any other stream id.
    Other(u8),
}

/// One record returned by [`LogStream`].
#[derive(Clone, Debug)]
pub struct LogEntry {
    /// Where the record came from.
    pub source: LogSource,
    /// The record payload. A record may hold part of a line, and a line may
    /// be split across records.
    pub data: Bytes,
}

/// Container log output. Records are produced as the bytes arrive.
///
/// A malformed or truncated frame is reported as [`Error::Protocol`], and the
/// stream ends after it.
pub struct LogStream {
    inner: ByteStream,
    buffer: BytesMut,
    raw: bool,
    finished: bool,
}

impl LogStream {
    pub(crate) fn new(stream: ByteStream, raw: bool) -> Self {
        Self {
            inner: stream,
            buffer: BytesMut::new(),
            raw,
            finished: false,
        }
    }

    /// Returns the next record that is already buffered, if there is one.
    fn next_buffered(&mut self) -> Option<Result<LogEntry, Error>> {
        if self.raw {
            if self.buffer.is_empty() {
                return None;
            }
            let data = std::mem::take(&mut self.buffer).freeze();
            return Some(Ok(LogEntry {
                source: LogSource::Stdout,
                data,
            }));
        }
        if self.buffer.len() < 8 {
            if self.finished && !self.buffer.is_empty() {
                let partial = self.buffer.len();
                self.buffer.clear();
                return Some(Err(Error::Protocol(format!(
                    "log stream ended inside a frame header ({partial} of 8 bytes)"
                ))));
            }
            return None;
        }
        if self.buffer[1..4] != [0, 0, 0] {
            self.buffer.clear();
            self.finished = true;
            return Some(Err(Error::Protocol(
                "container log frame has an invalid header; if the container has a TTY, \
                 use LogFormat::Raw"
                    .to_owned(),
            )));
        }
        let length = u32::from_be_bytes([
            self.buffer[4],
            self.buffer[5],
            self.buffer[6],
            self.buffer[7],
        ]) as usize;
        if self.buffer.len() >= 8 + length {
            let frame = self.buffer.split_to(8 + length);
            let source = match frame[0] {
                0 => LogSource::Stdin,
                1 => LogSource::Stdout,
                2 => LogSource::Stderr,
                3 => LogSource::System,
                other => LogSource::Other(other),
            };
            return Some(Ok(LogEntry {
                source,
                data: Bytes::copy_from_slice(&frame[8..]),
            }));
        }
        if self.finished {
            let have = self.buffer.len() - 8;
            self.buffer.clear();
            return Some(Err(Error::Protocol(format!(
                "log stream ended inside a frame: expected {length} bytes, got {have}"
            ))));
        }
        None
    }
}

impl Stream for LogStream {
    type Item = Result<LogEntry, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(item) = this.next_buffered() {
                return Poll::Ready(Some(item));
            }
            if this.finished {
                return Poll::Ready(None);
            }
            match Pin::new(&mut this.inner).poll_next(cx) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => {
                    this.buffer.clear();
                    this.finished = true;
                    return Poll::Ready(Some(Err(error)));
                }
                Poll::Ready(None) => this.finished = true,
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// Progress records from an image pull.
///
/// Podman reports a failed pull inside the stream, with HTTP 200. Such a
/// record is returned as [`Error::Stream`].
pub struct PullStream {
    lines: Lines,
}

impl PullStream {
    pub(crate) fn new(stream: ByteStream) -> Self {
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
            Poll::Ready(Some(Ok(line))) => Poll::Ready(Some(pull_record(&line))),
            Poll::Ready(Some(Err(error))) => Poll::Ready(Some(Err(error))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

fn pull_record(line: &[u8]) -> Result<LibpodImagesPullReport, Error> {
    let report: LibpodImagesPullReport = serde_json::from_slice(line)?;
    match report.error.as_deref() {
        Some(message) if !message.is_empty() => Err(Error::Stream(message.to_owned())),
        _ => Ok(report),
    }
}

/// One line of the stats stream. The all-containers endpoint wraps samples in
/// a `Stats` list; a bare sample is also accepted.
/// An error message as Podman writes it: either a plain string or an object
/// with a `message` field.
#[derive(Deserialize)]
#[serde(untagged)]
enum FailureText {
    Text(String),
    Model { message: Option<String> },
}

impl FailureText {
    fn into_message(self) -> String {
        match self {
            Self::Text(text) => text,
            Self::Model { message } => message.unwrap_or_default(),
        }
    }
}

/// One line of the stats stream.
///
/// The all-containers endpoint wraps samples in a `Stats` list, and may carry
/// an `Error` next to them. A bare sample is also accepted, and a line that is
/// only an error is reported as a failure.
#[derive(Deserialize)]
#[serde(untagged)]
enum StatsRecord {
    Report {
        #[serde(rename = "Stats")]
        stats: Vec<ContainerStats>,
        #[serde(rename = "Error", alias = "error", default)]
        error: Option<FailureText>,
    },
    Failure {
        #[serde(rename = "Error", alias = "error")]
        error: FailureText,
    },
    Sample(Box<ContainerStats>),
}

/// Live resource samples for containers. Each item describes one container at
/// one point in time. A failure reported by Podman inside the stream is an
/// [`Error::Stream`] item.
pub struct StatsStream {
    lines: Lines,
    pending: VecDeque<Result<ContainerStats, Error>>,
}

impl StatsStream {
    pub(crate) fn new(stream: ByteStream) -> Self {
        Self {
            lines: Lines::new(stream),
            pending: VecDeque::new(),
        }
    }
}

impl Stream for StatsStream {
    type Item = Result<ContainerStats, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(item) = this.pending.pop_front() {
                return Poll::Ready(Some(item));
            }
            match Pin::new(&mut this.lines).poll_next(cx) {
                Poll::Ready(Some(Ok(line))) => match serde_json::from_slice::<StatsRecord>(&line) {
                    Ok(StatsRecord::Report { stats, error }) => {
                        this.pending.extend(stats.into_iter().map(Ok));
                        if let Some(error) = error {
                            this.pending
                                .push_back(Err(Error::Stream(error.into_message())));
                        }
                    }
                    Ok(StatsRecord::Failure { error }) => {
                        this.pending
                            .push_back(Err(Error::Stream(error.into_message())));
                    }
                    Ok(StatsRecord::Sample(sample)) => this.pending.push_back(Ok(*sample)),
                    Err(error) => return Poll::Ready(Some(Err(error.into()))),
                },
                Poll::Ready(Some(Err(error))) => return Poll::Ready(Some(Err(error))),
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A byte stream that yields each chunk separately, as a socket might.
    fn chunked(chunks: &[&[u8]]) -> ByteStream {
        let items: Vec<Result<Bytes, Error>> = chunks
            .iter()
            .map(|chunk| Ok(Bytes::copy_from_slice(chunk)))
            .collect();
        ByteStream {
            inner: Box::pin(futures_util::stream::iter(items)),
        }
    }

    fn frame(stream_id: u8, payload: &[u8]) -> Vec<u8> {
        let mut bytes = vec![stream_id, 0, 0, 0];
        bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    #[tokio::test]
    async fn splits_log_frames_across_chunks() {
        let bytes = [
            1, 0, 0, 0, 0, 0, 0, 3, b'a', b'b', b'c', 2, 0, 0, 0, 0, 0, 0, 2, b'h', b'i',
        ];
        let mut stream = LogStream::new(chunked(&[&bytes[..5], &bytes[5..]]), false);
        let first = stream.next().await.unwrap().unwrap();
        assert_eq!(first.source, LogSource::Stdout);
        assert_eq!(first.data, "abc");
        let second = stream.next().await.unwrap().unwrap();
        assert_eq!(second.source, LogSource::Stderr);
        assert_eq!(second.data, "hi");
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn partial_header_at_end_is_a_protocol_error() {
        let bytes = [1, 0, 0, 0, 0, 0];
        let mut stream = LogStream::new(chunked(&[&bytes]), false);
        match stream.next().await.unwrap() {
            Err(Error::Protocol(message)) => assert!(message.contains("6 of 8"), "{message}"),
            other => panic!("unexpected item {other:?}"),
        }
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn truncated_payload_at_end_is_a_protocol_error() {
        let mut bytes = frame(1, b"hello");
        bytes.truncate(10);
        let mut stream = LogStream::new(chunked(&[&bytes]), false);
        assert!(matches!(stream.next().await, Some(Err(Error::Protocol(_)))));
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn tty_output_is_passed_through_raw() {
        let mut stream = LogStream::new(chunked(&[b"login: ", b"\r\nready\r\n"]), true);
        let mut text = Vec::new();
        while let Some(entry) = stream.next().await {
            let entry = entry.unwrap();
            assert_eq!(entry.source, LogSource::Stdout);
            text.extend_from_slice(&entry.data);
        }
        assert_eq!(text, b"login: \r\nready\r\n");
    }

    #[tokio::test]
    async fn tty_output_read_as_framed_reports_invalid_header() {
        let mut stream = LogStream::new(chunked(&[b"prs-hello\r\n"]), false);
        match stream.next().await.unwrap() {
            Err(Error::Protocol(message)) => assert!(message.contains("LogFormat::Raw")),
            other => panic!("unexpected item {other:?}"),
        }
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn splits_newline_delimited_records() {
        let mut lines = Lines::new(chunked(&[b"one\ntw", b"o\n\n  \nthree"]));
        assert_eq!(lines.next().await.unwrap().unwrap(), "one");
        assert_eq!(lines.next().await.unwrap().unwrap(), "two");
        assert_eq!(lines.next().await.unwrap().unwrap(), "three");
        assert!(lines.next().await.is_none());
    }

    #[tokio::test]
    async fn pull_report_with_error_is_an_error_item() {
        let body = concat!(
            "{\"stream\":\"Pulling image\"}\n",
            "{\"error\":\"unable to pull docker.io/library/nope: manifest unknown\"}\n",
        );
        let mut stream = PullStream::new(chunked(&[body.as_bytes()]));
        let first = stream.next().await.unwrap().unwrap();
        assert_eq!(first.stream.as_deref(), Some("Pulling image"));
        match stream.next().await.unwrap() {
            Err(Error::Stream(message)) => assert!(message.contains("manifest unknown")),
            other => panic!("unexpected item {other:?}"),
        }
    }

    #[tokio::test]
    async fn stats_stream_accepts_wrapped_and_bare_samples() {
        let body = concat!(
            "{\"Stats\":[{\"Name\":\"a\",\"MemUsage\":10},{\"Name\":\"b\",\"MemUsage\":20}]}\n",
            "{\"Name\":\"c\",\"MemUsage\":30}\n",
            "{\"Stats\":[]}\n",
        );
        let samples: Vec<(Option<String>, Option<i64>)> =
            StatsStream::new(chunked(&[body.as_bytes()]))
                .map(|sample| {
                    let sample = sample.unwrap();
                    (sample.name, sample.mem_usage)
                })
                .collect()
                .await;
        assert_eq!(
            samples,
            [
                (Some("a".to_owned()), Some(10)),
                (Some("b".to_owned()), Some(20)),
                (Some("c".to_owned()), Some(30)),
            ]
        );
    }

    #[tokio::test]
    async fn stats_errors_inside_the_stream_are_error_items() {
        let body = concat!(
            "{\"Stats\":[{\"Name\":\"a\"}],\"Error\":\"sampling failed\"}\n",
            "{\"error\":{\"message\":\"no such container\"}}\n",
        );
        let items: Vec<Result<ContainerStats, Error>> =
            StatsStream::new(chunked(&[body.as_bytes()]))
                .collect()
                .await;
        assert!(items[0].is_ok());
        assert!(matches!(&items[1], Err(Error::Stream(m)) if m == "sampling failed"));
        assert!(matches!(&items[2], Err(Error::Stream(m)) if m == "no such container"));
        assert_eq!(items.len(), 3);
    }
}
