use std::collections::HashMap;
use std::path::Path;

use bytes::Bytes;
use hyper::Method;

use crate::{
    ByteStream, Error, LogFormat, LogStream, Podman, StatsStream,
    api::StateChange,
    models::{
        CheckpointReport, ContainerCreateResponse, InspectContainerData, LibpodContainersRmReport,
        ListContainer, RestoreReport, SpecGenerator, generated::WaitResponse,
    },
    uri::{Query, segment},
};

/// Container endpoints. Obtained from [`Podman::containers`].
pub struct Containers<'a> {
    pub(crate) client: &'a Podman,
}

/// Options for [`Containers::list`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct ListOptions {
    /// Include stopped containers.
    pub all: bool,
    /// Return at most this many containers.
    pub limit: Option<u32>,
    /// Include namespace information.
    pub namespace: bool,
    /// Filters in Podman's format, such as `name` -> `["web"]`.
    pub filters: HashMap<String, Vec<String>>,
}

impl ListOptions {
    /// Sets [`ListOptions::all`].
    pub fn with_all(mut self, all: bool) -> Self {
        self.all = all;
        self
    }

    /// Sets [`ListOptions::limit`].
    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets [`ListOptions::namespace`].
    pub fn with_namespace(mut self, namespace: bool) -> Self {
        self.namespace = namespace;
        self
    }

    /// Adds a filter value for `key`, such as `("status", "running")`.
    pub fn with_filter(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.filters
            .entry(key.into())
            .or_default()
            .push(value.into());
        self
    }
}

/// Options for [`Containers::remove`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct RemoveOptions {
    /// Kill a running container before removing it.
    pub force: bool,
    /// Remove anonymous volumes attached to the container.
    pub delete_volumes: bool,
    /// Remove the dependent containers too.
    pub depend: bool,
    /// Do not fail when the container does not exist.
    pub ignore: bool,
    /// Seconds to wait before killing a running container.
    pub timeout: Option<u32>,
}

impl RemoveOptions {
    /// Sets [`RemoveOptions::force`].
    pub fn with_force(mut self, force: bool) -> Self {
        self.force = force;
        self
    }

    /// Sets [`RemoveOptions::delete_volumes`].
    pub fn with_delete_volumes(mut self, delete_volumes: bool) -> Self {
        self.delete_volumes = delete_volumes;
        self
    }

    /// Sets [`RemoveOptions::depend`].
    pub fn with_depend(mut self, depend: bool) -> Self {
        self.depend = depend;
        self
    }

    /// Sets [`RemoveOptions::ignore`].
    pub fn with_ignore(mut self, ignore: bool) -> Self {
        self.ignore = ignore;
        self
    }

    /// Sets [`RemoveOptions::timeout`].
    pub fn with_timeout(mut self, timeout: u32) -> Self {
        self.timeout = Some(timeout);
        self
    }
}

/// Options for [`Containers::logs`].
#[non_exhaustive]
#[derive(Clone, Debug)]
pub struct LogsOptions {
    /// Keep the connection open and stream new output.
    pub follow: bool,
    /// Include standard output.
    pub stdout: bool,
    /// Include standard error.
    pub stderr: bool,
    /// Only output since this UNIX timestamp.
    pub since: Option<String>,
    /// Only output before this UNIX timestamp.
    pub until: Option<String>,
    /// Prefix each line with its timestamp.
    pub timestamps: bool,
    /// Number of lines from the end, or `all`.
    pub tail: Option<String>,
    /// How the bytes are read. The default, [`LogFormat::Multiplexed`], is
    /// correct for TTY and non-TTY containers on the libpod endpoint.
    pub format: LogFormat,
}

impl Default for LogsOptions {
    fn default() -> Self {
        Self {
            follow: false,
            stdout: true,
            stderr: true,
            since: None,
            until: None,
            timestamps: false,
            tail: Some("all".to_owned()),
            format: LogFormat::Multiplexed,
        }
    }
}

impl LogsOptions {
    /// Sets [`LogsOptions::follow`].
    pub fn with_follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    /// Sets [`LogsOptions::stdout`] and [`LogsOptions::stderr`].
    pub fn with_streams(mut self, stdout: bool, stderr: bool) -> Self {
        self.stdout = stdout;
        self.stderr = stderr;
        self
    }

    /// Sets [`LogsOptions::since`].
    pub fn with_since(mut self, since: impl Into<String>) -> Self {
        self.since = Some(since.into());
        self
    }

    /// Sets [`LogsOptions::until`].
    pub fn with_until(mut self, until: impl Into<String>) -> Self {
        self.until = Some(until.into());
        self
    }

    /// Sets [`LogsOptions::timestamps`].
    pub fn with_timestamps(mut self, timestamps: bool) -> Self {
        self.timestamps = timestamps;
        self
    }

    /// Sets [`LogsOptions::tail`].
    pub fn with_tail(mut self, tail: impl Into<String>) -> Self {
        self.tail = Some(tail.into());
        self
    }

    /// Sets [`LogsOptions::format`].
    pub fn with_format(mut self, format: LogFormat) -> Self {
        self.format = format;
        self
    }
}

/// Options for [`Containers::checkpoint`] and [`Containers::checkpoint_export`].
/// Checkpointing needs CRIU and a root Podman service.
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct CheckpointOptions {
    /// Keep the checkpoint files after restore.
    pub keep: bool,
    /// Leave the container running after the checkpoint.
    pub leave_running: bool,
    /// Checkpoint established TCP connections.
    pub tcp_established: bool,
    /// Take a pre-dump for incremental checkpoints.
    pub pre_checkpoint: bool,
    /// Use the previous pre-dump.
    pub with_previous: bool,
    /// Checkpoint held file locks.
    pub file_locks: bool,
    /// Ask CRIU to print statistics.
    pub print_stats: bool,
}

impl CheckpointOptions {
    /// Sets [`CheckpointOptions::keep`].
    pub fn with_keep(mut self, keep: bool) -> Self {
        self.keep = keep;
        self
    }

    /// Sets [`CheckpointOptions::leave_running`].
    pub fn with_leave_running(mut self, leave_running: bool) -> Self {
        self.leave_running = leave_running;
        self
    }

    /// Sets [`CheckpointOptions::tcp_established`].
    pub fn with_tcp_established(mut self, tcp_established: bool) -> Self {
        self.tcp_established = tcp_established;
        self
    }

    /// Sets [`CheckpointOptions::pre_checkpoint`].
    pub fn with_pre_checkpoint(mut self, pre_checkpoint: bool) -> Self {
        self.pre_checkpoint = pre_checkpoint;
        self
    }

    /// Sets [`CheckpointOptions::with_previous`].
    pub fn with_previous(mut self, with_previous: bool) -> Self {
        self.with_previous = with_previous;
        self
    }

    /// Sets [`CheckpointOptions::file_locks`].
    pub fn with_file_locks(mut self, file_locks: bool) -> Self {
        self.file_locks = file_locks;
        self
    }

    /// Sets [`CheckpointOptions::print_stats`].
    pub fn with_print_stats(mut self, print_stats: bool) -> Self {
        self.print_stats = print_stats;
        self
    }
}

/// Options for [`Containers::restore`] and [`Containers::restore_import`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct RestoreOptions {
    /// Name for the restored container.
    pub name: Option<String>,
    /// Keep the checkpoint files after restore.
    pub keep: bool,
    /// Restore established TCP connections.
    pub tcp_established: bool,
    /// Do not check the root filesystem for changes.
    pub ignore_root_fs: bool,
    /// Do not restore volumes.
    pub ignore_volumes: bool,
    /// Ignore a static IP address in the checkpoint.
    pub ignore_static_ip: bool,
    /// Ignore a static MAC address in the checkpoint.
    pub ignore_static_mac: bool,
    /// Restore held file locks.
    pub file_locks: bool,
    /// Ask CRIU to print statistics.
    pub print_stats: bool,
    /// Pod to restore the container into.
    pub pod: Option<String>,
}

impl RestoreOptions {
    /// Sets [`RestoreOptions::name`].
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets [`RestoreOptions::keep`].
    pub fn with_keep(mut self, keep: bool) -> Self {
        self.keep = keep;
        self
    }

    /// Sets [`RestoreOptions::tcp_established`].
    pub fn with_tcp_established(mut self, tcp_established: bool) -> Self {
        self.tcp_established = tcp_established;
        self
    }

    /// Sets [`RestoreOptions::ignore_root_fs`].
    pub fn with_ignore_root_fs(mut self, ignore_root_fs: bool) -> Self {
        self.ignore_root_fs = ignore_root_fs;
        self
    }

    /// Sets [`RestoreOptions::ignore_volumes`].
    pub fn with_ignore_volumes(mut self, ignore_volumes: bool) -> Self {
        self.ignore_volumes = ignore_volumes;
        self
    }

    /// Sets [`RestoreOptions::ignore_static_ip`].
    pub fn with_ignore_static_ip(mut self, ignore_static_ip: bool) -> Self {
        self.ignore_static_ip = ignore_static_ip;
        self
    }

    /// Sets [`RestoreOptions::ignore_static_mac`].
    pub fn with_ignore_static_mac(mut self, ignore_static_mac: bool) -> Self {
        self.ignore_static_mac = ignore_static_mac;
        self
    }

    /// Sets [`RestoreOptions::file_locks`].
    pub fn with_file_locks(mut self, file_locks: bool) -> Self {
        self.file_locks = file_locks;
        self
    }

    /// Sets [`RestoreOptions::print_stats`].
    pub fn with_print_stats(mut self, print_stats: bool) -> Self {
        self.print_stats = print_stats;
        self
    }

    /// Sets [`RestoreOptions::pod`].
    pub fn with_pod(mut self, pod: impl Into<String>) -> Self {
        self.pod = Some(pod.into());
        self
    }
}

fn filters(filters: &HashMap<String, Vec<String>>) -> Option<String> {
    if filters.is_empty() {
        None
    } else {
        serde_json::to_string(filters).ok()
    }
}

impl Containers<'_> {
    /// Creates a container from a spec. The container is not started.
    pub async fn create(&self, spec: &SpecGenerator) -> Result<ContainerCreateResponse, Error> {
        self.client
            .json(Method::POST, "containers/create", &Query::new(), Some(spec))
            .await
    }

    /// Starts a container. Returns [`StateChange::Unchanged`] when it was
    /// already running.
    pub async fn start(&self, name: &str) -> Result<StateChange, Error> {
        self.client
            .state_change(
                &format!("containers/{}/start", segment(name)),
                &Query::new(),
            )
            .await
    }

    /// Stops a container, waiting `timeout` seconds before killing it. Returns
    /// [`StateChange::Unchanged`] when it was already stopped.
    pub async fn stop(&self, name: &str, timeout: Option<u32>) -> Result<StateChange, Error> {
        let mut query = Query::new();
        query.push_opt("timeout", timeout);
        self.client
            .state_change(&format!("containers/{}/stop", segment(name)), &query)
            .await
    }

    /// Sends a signal to a container. The default signal is `KILL`.
    pub async fn kill(&self, name: &str, signal: Option<&str>) -> Result<(), Error> {
        let mut query = Query::new();
        query.push_opt("signal", signal);
        self.client
            .empty(
                Method::POST,
                &format!("containers/{}/kill", segment(name)),
                &query,
            )
            .await
    }

    /// Removes a container and returns one report per removed container.
    pub async fn remove(
        &self,
        name: &str,
        options: &RemoveOptions,
    ) -> Result<Vec<LibpodContainersRmReport>, Error> {
        let mut query = Query::new();
        query.push_bool("force", options.force);
        query.push_bool("v", options.delete_volumes);
        query.push_bool("depend", options.depend);
        query.push_bool("ignore", options.ignore);
        query.push_opt("timeout", options.timeout);
        self.client
            .json(
                Method::DELETE,
                &format!("containers/{}", segment(name)),
                &query,
                None::<&()>,
            )
            .await
    }

    /// Returns the full inspect document of a container.
    pub async fn inspect(&self, name: &str) -> Result<InspectContainerData, Error> {
        self.client
            .json(
                Method::GET,
                &format!("containers/{}/json", segment(name)),
                &Query::new(),
                None::<&()>,
            )
            .await
    }

    /// Lists containers.
    pub async fn list(&self, options: &ListOptions) -> Result<Vec<ListContainer>, Error> {
        let mut query = Query::new();
        query.push_bool("all", options.all);
        query.push_opt("limit", options.limit);
        query.push_bool("namespace", options.namespace);
        query.push_opt("filters", filters(&options.filters));
        self.client
            .json(Method::GET, "containers/json", &query, None::<&()>)
            .await
    }

    /// Waits for the container to stop and returns its exit code.
    pub async fn wait(&self, name: &str) -> Result<i64, Error> {
        let body: Bytes = self
            .client
            .raw_body(
                Method::POST,
                &format!("containers/{}/wait", segment(name)),
                &Query::new(),
            )
            .await?;
        let text = String::from_utf8_lossy(&body);
        if let Ok(code) = text.trim().parse() {
            return Ok(code);
        }
        let value: WaitResponse = serde_json::from_slice(&body)?;
        Ok(value.status_code)
    }

    /// Streams the container's logs.
    ///
    /// The libpod endpoint frames every record with a stream header, for TTY
    /// containers too, so the default [`LogFormat::Multiplexed`] reads them
    /// correctly without an extra request. [`LogFormat::Raw`] disables header
    /// parsing and is only an escape hatch.
    pub async fn logs(&self, name: &str, options: &LogsOptions) -> Result<LogStream, Error> {
        let raw = options.format == LogFormat::Raw;
        let mut query = Query::new();
        query.push_bool("follow", options.follow);
        query.push_bool("stdout", options.stdout);
        query.push_bool("stderr", options.stderr);
        query.push_opt("since", options.since.as_deref());
        query.push_opt("until", options.until.as_deref());
        query.push_bool("timestamps", options.timestamps);
        query.push_opt("tail", options.tail.as_deref());
        let stream = self
            .client
            .byte_stream(
                Method::GET,
                &format!("containers/{}/logs", segment(name)),
                &query,
            )
            .await?;
        Ok(LogStream::new(ByteStream::new(stream), raw))
    }

    /// Streams resource samples for one container until it stops or is
    /// removed. Uses `GET /libpod/containers/stats`, which replaces the
    /// deprecated per-container endpoint.
    pub async fn stats(&self, name: &str) -> Result<StatsStream, Error> {
        let mut query = Query::new();
        query.push("containers", name);
        query.push_bool("stream", true);
        let stream = self
            .client
            .byte_stream(Method::GET, "containers/stats", &query)
            .await?;
        Ok(StatsStream::new(ByteStream::new(stream)))
    }

    /// Checkpoints a container in place. The checkpoint is kept on the host,
    /// so the container can be restored with [`Containers::restore`].
    pub async fn checkpoint(
        &self,
        name: &str,
        options: &CheckpointOptions,
    ) -> Result<CheckpointReport, Error> {
        self.client
            .json(
                Method::POST,
                &format!("containers/{}/checkpoint", segment(name)),
                &checkpoint_query(options, false),
                None::<&()>,
            )
            .await
    }

    /// Checkpoints a container and returns the exported archive as a stream.
    /// The archive is not read into memory; poll the stream to receive it.
    pub async fn checkpoint_export(
        &self,
        name: &str,
        options: &CheckpointOptions,
    ) -> Result<ByteStream, Error> {
        let stream = self
            .client
            .byte_stream(
                Method::POST,
                &format!("containers/{}/checkpoint", segment(name)),
                &checkpoint_query(options, true),
            )
            .await?;
        Ok(ByteStream::new(stream))
    }

    /// Checkpoints a container and writes the exported archive to `path`,
    /// chunk by chunk.
    pub async fn checkpoint_export_to_file(
        &self,
        name: &str,
        options: &CheckpointOptions,
        path: impl AsRef<Path>,
    ) -> Result<(), Error> {
        use futures_util::StreamExt;
        use tokio::io::AsyncWriteExt;

        let mut archive = self.checkpoint_export(name, options).await?;
        let mut file = tokio::fs::File::create(path).await.map_err(Error::Io)?;
        while let Some(chunk) = archive.next().await {
            file.write_all(&chunk?).await.map_err(Error::Io)?;
        }
        file.flush().await.map_err(Error::Io)?;
        Ok(())
    }

    /// Restores a container from its checkpoint in place.
    pub async fn restore(
        &self,
        name: &str,
        options: &RestoreOptions,
    ) -> Result<RestoreReport, Error> {
        self.client
            .json(
                Method::POST,
                &format!("containers/{}/restore", segment(name)),
                &restore_query(options, false),
                None::<&()>,
            )
            .await
    }

    /// Restores a container from a checkpoint archive read from `path`. The
    /// file is sent in chunks, not read into memory.
    pub async fn restore_import_from_file(
        &self,
        name: &str,
        options: &RestoreOptions,
        path: impl AsRef<Path>,
    ) -> Result<RestoreReport, Error> {
        let file = tokio::fs::File::open(path).await.map_err(Error::Io)?;
        let chunks = futures_util::stream::unfold(file, |mut file| async move {
            use tokio::io::AsyncReadExt;
            let mut buffer = vec![0u8; 64 * 1024];
            match file.read(&mut buffer).await {
                Ok(0) => None,
                Ok(read) => {
                    buffer.truncate(read);
                    Some((Ok::<Bytes, std::io::Error>(Bytes::from(buffer)), file))
                }
                Err(error) => Some((Err(error), file)),
            }
        });
        self.restore_import(name, options, chunks).await
    }

    /// Restores a container from a stream of archive bytes. Each item is
    /// sent as soon as it is produced.
    ///
    /// `name` is the name of the restored container. For imports Podman
    /// ignores the path segment and reads the name from the `name` query
    /// parameter, which this method always sends. If `options.name` is also
    /// set it must equal `name`; otherwise the call fails with
    /// [`Error::Protocol`] before any request is sent.
    pub async fn restore_import<S, E>(
        &self,
        name: &str,
        options: &RestoreOptions,
        stream: S,
    ) -> Result<RestoreReport, Error>
    where
        S: futures_core::Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        if let Some(requested) = options
            .name
            .as_deref()
            .filter(|requested| *requested != name)
        {
            return Err(Error::Protocol(format!(
                "RestoreOptions::name is {requested:?} but the container is imported as {name:?}"
            )));
        }
        let mut options = options.clone();
        options.name = Some(name.to_owned());
        self.client
            .send_stream(
                Method::POST,
                &format!("containers/{}/restore", segment(name)),
                &restore_query(&options, true),
                "application/x-tar",
                stream,
            )
            .await
    }
}

fn checkpoint_query(options: &CheckpointOptions, export: bool) -> Query {
    let mut query = Query::new();
    query.push_bool("keep", options.keep);
    query.push_bool("leaveRunning", options.leave_running);
    query.push_bool("tcpEstablished", options.tcp_established);
    query.push_bool("preCheckpoint", options.pre_checkpoint);
    query.push_bool("withPrevious", options.with_previous);
    query.push_bool("fileLocks", options.file_locks);
    query.push_bool("printStats", options.print_stats);
    if export {
        query.push_bool("export", true);
    }
    query
}

fn restore_query(options: &RestoreOptions, import: bool) -> Query {
    let mut query = Query::new();
    query.push_opt("name", options.name.as_deref());
    query.push_bool("keep", options.keep);
    query.push_bool("tcpEstablished", options.tcp_established);
    query.push_bool("ignoreRootFS", options.ignore_root_fs);
    query.push_bool("ignoreVolumes", options.ignore_volumes);
    query.push_bool("ignoreStaticIP", options.ignore_static_ip);
    query.push_bool("ignoreStaticMAC", options.ignore_static_mac);
    query.push_bool("fileLocks", options.file_locks);
    query.push_bool("printStats", options.print_stats);
    query.push_opt("pod", options.pod.as_deref());
    if import {
        query.push_bool("import", true);
    }
    query
}
