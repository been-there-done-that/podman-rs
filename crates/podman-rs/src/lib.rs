//! An async client for Podman's native (libpod) REST API.
//!
//! The client speaks HTTP/1.1 over Podman's Unix socket, using tokio and hyper.
//! Request and response models are generated from Podman's API specification;
//! the types most callers need are re-exported from [`models`].
//!
//! ```no_run
//! use podman_rs::{Podman, RemoveOptions, models::SpecGenerator};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), podman_rs::Error> {
//!     let podman = Podman::unix("/run/podman/podman.sock");
//!
//!     println!("ping: {}", podman.system().ping().await?);
//!
//!     let spec = SpecGenerator {
//!         name: Some("prs-example".to_owned()),
//!         image: Some("docker.io/library/alpine:latest".to_owned()),
//!         command: vec!["echo".to_owned(), "hello".to_owned()],
//!         ..Default::default()
//!     };
//!     let created = podman.containers().create(&spec).await?;
//!     podman.containers().start(&created.id).await?;
//!     let code = podman.containers().wait(&created.id).await?;
//!     println!("exit code: {code}");
//!
//!     podman.containers().remove(&created.id, &RemoveOptions::default()).await?;
//!     Ok(())
//! }
//! ```
//!
//! # Behaviour to know about
//!
//! - **Connections.** Each request opens a new connection to the socket. There
//!   is no pool. A [`Podman`] value is cheap to clone and can be shared.
//! - **Already in state.** `start` and `stop` return [`StateChange`]. Podman's
//!   `304 Not Modified` (already running or already stopped) is `Ok` with
//!   [`StateChange::Unchanged`], not an error.
//! - **Errors.** A non-2xx answer is [`Error::Api`], with Podman's message and
//!   HTTP status. A failure reported inside a successful stream (for example a
//!   failed image pull) is [`Error::Stream`].
//! - **Logs.** The libpod logs endpoint frames every record with a stream
//!   header, for TTY containers too. [`LogFormat::Multiplexed`], the default,
//!   parses those headers. A TTY container's output arrives on stdout. See
//!   [`LogFormat`].
//! - **Statistics.** [`Containers::stats`] uses `GET /libpod/containers/stats`,
//!   which replaces the deprecated per-container endpoint.
//! - **Checkpoints.** Checkpoint and restore need a root Podman service with
//!   CRIU installed.

mod api;
mod client;
mod error;
mod stream;
mod uri;

/// Request and response types.
///
/// The types most callers need are re-exported here. Everything else generated
/// from the Podman specification is in [`models::generated`].
pub mod models {
    /// Every type generated from the Podman API specification. These follow
    /// the Podman spec and may change between Podman versions.
    // The doc comments are copied from the Podman spec, which uses Go-style
    // brackets and bare URLs that rustdoc cannot resolve.
    #[allow(
        clippy::all,
        rustdoc::broken_intra_doc_links,
        rustdoc::bare_urls,
        rustdoc::invalid_html_tags
    )]
    #[path = "generated.rs"]
    pub mod generated;

    mod extra;

    pub use extra::{CheckpointReport, RestoreReport};
    pub use generated::{
        AuthConfig, ContainerCreateResponse, ContainerStats, ErrorModel, IdMap, IdMappingOptions,
        InspectContainerData, LibpodContainersRmReport, LibpodImageSummary, LibpodImagesPullReport,
        LibpodImagesRemoveReport, LibpodInfo, ListContainer, Namespace, NamespaceMode, Network,
        NetworkCreateLibpod, NetworkInspectReport, NetworkRmReport, SpecGenerator,
        SystemComponentVersion, VolumeConfigResponse, VolumeCreateOptions,
    };
}

pub use api::{
    CheckpointOptions, Containers, ImageListOptions, ImageRemoveOptions, Images, ListOptions,
    LogsOptions, NetworkRemoveOptions, Networks, PullOptions, RemoveOptions, RestoreOptions,
    StateChange, System, VolumeRemoveOptions, Volumes,
};
pub use client::Podman;
pub use error::Error;
pub use stream::{ByteStream, LogEntry, LogFormat, LogSource, LogStream, PullStream, StatsStream};

#[cfg(test)]
mod client_tests;
#[cfg(test)]
mod test_server;
#[cfg(test)]
mod unit_tests;
