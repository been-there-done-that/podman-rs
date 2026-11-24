//! Types that are not present in the Podman API specification, and hand-written
//! helpers for generated types.

use serde::{Deserialize, Serialize};

use super::generated::NamespaceMode;

impl NamespaceMode {
    /// Lets Podman choose the user namespace mode (`auto`).
    pub fn auto() -> Self {
        Self("auto".to_owned())
    }

    /// Shares the host's namespace (`host`).
    pub fn host() -> Self {
        Self("host".to_owned())
    }

    /// Gives the container its own namespace (`private`).
    pub fn private() -> Self {
        Self("private".to_owned())
    }

    /// Keeps the caller's user ID mapped to the same ID in the container
    /// (`keep-id`).
    pub fn keep_id() -> Self {
        Self("keep-id".to_owned())
    }

    /// Joins the namespace of another container (`container:<name>`).
    pub fn container(name: &str) -> Self {
        Self(format!("container:{name}"))
    }

    /// The mode as Podman spells it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Result of an in-place checkpoint. Podman returns this instead of a
/// checkpoint archive when `export` is not requested.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct CheckpointReport {
    #[serde(rename = "Id", default)]
    pub id: String,
    #[serde(rename = "runtime_checkpoint_duration", default)]
    pub runtime_duration: i64,
    #[serde(
        rename = "criu_statistics",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub criu_statistics: Option<serde_json::Value>,
}

/// Result of an in-place or imported restore.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct RestoreReport {
    #[serde(rename = "Id", default)]
    pub id: String,
    #[serde(rename = "runtime_restore_duration", default)]
    pub runtime_duration: i64,
    #[serde(
        rename = "criu_statistics",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub criu_statistics: Option<serde_json::Value>,
}
