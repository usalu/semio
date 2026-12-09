//! 🗄️ log storage behind the process-wide typed, retained database I/O lane.
#![allow(async_fn_in_trait)]
extern crate semio_os_kernel as pack;

//#region 🔖️LogStorage
#[cfg(not(target_arch = "wasm32"))]
#[path = "💽️log-storage/🦀️.rs"]
mod log_storage;

#[cfg(not(target_arch = "wasm32"))]
pub use log_storage::{LogStorage, OpenHandle, OpenPhase, OpenProgress};
//#endregion 🔖️LogStorage
