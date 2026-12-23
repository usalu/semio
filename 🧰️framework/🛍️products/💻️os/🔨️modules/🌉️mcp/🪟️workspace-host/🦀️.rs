//! 🪟️ The headless workspace and its gateway backend.

extern crate semio_os_kernel as store;

#[path = "../🏠️workspace/🛂️gateway-backend/🦀️.rs"]
pub mod gateway_backend;

#[path = "../🏠️workspace/🕰️artifact-history/🦀️.rs"]
pub mod artifact_history;

#[cfg(not(target_arch = "wasm32"))]
#[path = "../🏠️workspace/🗳️merge-policy/🦀️.rs"]
pub mod merge_policy;

#[path = "../🏠️workspace/🪪️headless-workspace-state/🦀️.rs"]
pub mod headless_workspace_state;

#[path = "../🏠️workspace/💡️inference-facade/🦀️.rs"]
pub mod inference_facade;

#[path = "../🏠️workspace/🦀️.rs"]
pub mod workspace;

#[cfg(test)]
#[path = "../🏠️workspace/🧪️tests/🔬️long/🦀️.rs"]
pub mod workspace_long;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../🏠️workspace/🧪️tests/⏱️gis-native-load/🦀️.rs"]
mod gis_native_load;
