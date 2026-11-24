//! Types that are not present in the Podman API specification.

use serde::{Deserialize, Serialize};

/// A statistics sample from the Podman stats stream. The API specification
/// does not describe this response, so the shape is recorded here.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct StatsSample {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preread: Option<String>,
    #[serde(default)]
    pub num_procs: u64,
    #[serde(default)]
    pub pids_stats: serde_json::Value,
    #[serde(default)]
    pub blkio_stats: serde_json::Value,
    #[serde(default)]
    pub storage_stats: serde_json::Value,
    #[serde(default)]
    pub cpu_stats: serde_json::Value,
    #[serde(default)]
    pub precpu_stats: serde_json::Value,
    #[serde(default)]
    pub memory_stats: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(rename = "Id", default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default)]
    pub networks: std::collections::HashMap<String, serde_json::Value>,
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
