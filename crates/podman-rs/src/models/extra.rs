//! Types that are not present in the Podman API specification.

use serde::{Deserialize, Serialize};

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
