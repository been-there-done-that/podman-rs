//! An async client for Podman's native REST API.

mod api;
mod client;
mod error;
mod stream;
mod uri;

pub mod models {
    #[allow(clippy::all, dead_code)]
    #[path = "generated.rs"]
    mod generated;

    pub use generated::*;
    mod extra;
    pub use extra::*;
}

pub use api::{
    CheckpointOptions, Containers, Images, ListOptions, LogsOptions, Networks, PullOptions,
    RemoveOptions, RestoreOptions, StateChange, System, Volumes,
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
