#[allow(clippy::all, dead_code)]
#[path = "models/generated.rs"]
mod generated;

pub mod models {
    pub use crate::generated::*;
}
