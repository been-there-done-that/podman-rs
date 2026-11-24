//! An async client for Podman's native REST API.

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
    #[allow(clippy::all, dead_code)]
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
