mod containers;
mod images;
mod networks;
mod system;
mod volumes;

/// Outcome of a request that moves a resource to a new state, such as starting
/// or stopping a container.
///
/// Podman answers `304 Not Modified` when the resource is already in the
/// requested state. That is not an error: it is reported as
/// [`StateChange::Unchanged`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StateChange {
    /// The resource changed state.
    Changed,
    /// The resource was already in the requested state, so nothing changed.
    Unchanged,
}

pub use containers::{
    CheckpointOptions, Containers, ListOptions, LogsOptions, RemoveOptions, RestoreOptions,
};
pub use images::{ImageListOptions, ImageRemoveOptions, Images, PullOptions};
pub use networks::{NetworkRemoveOptions, Networks};
pub use system::System;
pub use volumes::{VolumeRemoveOptions, Volumes};
