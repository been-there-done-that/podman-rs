use std::collections::HashMap;
use std::path::Path;

use bytes::Bytes;
use hyper::Method;

use crate::{
    ByteStream, Error, LogFormat, LogStream, Podman, StatsStream,
    api::StateChange,
    models::{
        CheckpointReport, ContainerCreateResponse, InspectContainerData, LibpodContainersRmReport,
        ListContainer, RestoreReport,
    },
    uri::{Query, segment},
};

pub struct Containers<'a> {
    pub(crate) client: &'a Podman,
}

#[derive(Clone, Debug, Default)]
pub struct ListOptions {
    pub all: bool,
    pub limit: Option<u32>,
    pub namespace: bool,
    pub filters: HashMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default)]
pub struct RemoveOptions {
    pub force: bool,
    pub delete_volumes: bool,
    pub depend: bool,
    pub ignore: bool,
    pub timeout: Option<u32>,
}

/// Options for [`Containers::logs`].
#[derive(Clone, Debug)]
pub struct LogsOptions {
    pub follow: bool,
    pub stdout: bool,
    pub stderr: bool,
    pub since: Option<String>,
    pub until: Option<String>,
    pub timestamps: bool,
    pub tail: Option<String>,
    /// How the output is framed. The default, [`LogFormat::Auto`], inspects
    /// the container so that TTY and non-TTY containers both work.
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
            format: LogFormat::Auto,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct CheckpointOptions {
    pub keep: bool,
    pub leave_running: bool,
    pub tcp_established: bool,
    pub pre_checkpoint: bool,
    pub with_previous: bool,
    pub file_locks: bool,
    pub print_stats: bool,
}

#[derive(Clone, Debug, Default)]
pub struct RestoreOptions {
    pub name: Option<String>,
    pub keep: bool,
    pub tcp_established: bool,
    pub ignore_root_fs: bool,
    pub ignore_volumes: bool,
    pub ignore_static_ip: bool,
    pub ignore_static_mac: bool,
    pub file_locks: bool,
    pub print_stats: bool,
    pub pod: Option<String>,
}

fn filters(filters: &HashMap<String, Vec<String>>) -> Option<String> {
    if filters.is_empty() {
        None
    } else {
        serde_json::to_string(filters).ok()
    }
}

impl Containers<'_> {
    pub async fn create(
        &self,
        spec: &crate::models::SpecGenerator,
    ) -> Result<ContainerCreateResponse, Error> {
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
        let path = format!("containers/{}/wait", segment(name));
        let response = self
            .client
            .send(
                Method::POST,
                &path,
                &Query::new(),
                Vec::new(),
                http_body_util::Full::new(Bytes::new()),
            )
            .await?;
        let body = crate::client::collect(response.into_body()).await?;
        let text = String::from_utf8_lossy(&body);
        if let Ok(code) = text.trim().parse() {
            return Ok(code);
        }
        let value: crate::models::WaitResponse = serde_json::from_slice(&body)?;
        Ok(value.status_code)
    }

    /// Streams the container's logs.
    ///
    /// With [`LogFormat::Auto`] (the default) the container is inspected first,
    /// because Podman sends TTY output unframed and everything else framed.
    /// Pass [`LogFormat::Raw`] or [`LogFormat::Multiplexed`] to skip the
    /// inspect request when the container's TTY setting is already known.
    pub async fn logs(&self, name: &str, options: &LogsOptions) -> Result<LogStream, Error> {
        let raw = match options.format {
            LogFormat::Raw => true,
            LogFormat::Multiplexed => false,
            LogFormat::Auto => self
                .inspect(name)
                .await?
                .config
                .and_then(|config| config.tty)
                .unwrap_or(false),
        };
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
    pub async fn checkpoint_export(
        &self,
        name: &str,
        options: &CheckpointOptions,
    ) -> Result<crate::ByteStream, Error> {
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

    /// Checkpoints a container and writes the exported archive to `path`.
    pub async fn checkpoint_export_to_file(
        &self,
        name: &str,
        options: &CheckpointOptions,
        path: impl AsRef<Path>,
    ) -> Result<(), Error> {
        let bytes = self
            .checkpoint_export(name, options)
            .await?
            .to_bytes()
            .await?;
        tokio::fs::write(path, bytes).await.map_err(Error::Io)?;
        Ok(())
    }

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

    /// Restores a container from a checkpoint archive read from `path`.
    pub async fn restore_import_from_file(
        &self,
        name: &str,
        options: &RestoreOptions,
        path: impl AsRef<Path>,
    ) -> Result<RestoreReport, Error> {
        let data = tokio::fs::read(path).await.map_err(Error::Io)?;
        let stream = futures_util::stream::iter(vec![Ok::<Bytes, std::io::Error>(data.into())]);
        self.restore_import(name, options, stream).await
    }

    /// Restores a container from a stream of archive bytes.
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
        self.client
            .send_stream(
                Method::POST,
                &format!("containers/{}/restore", segment(name)),
                &restore_query(options, true),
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
