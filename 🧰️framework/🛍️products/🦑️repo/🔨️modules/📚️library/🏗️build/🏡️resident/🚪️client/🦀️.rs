//! 🛰️ Native warm start and status client for the machine graph service.

#[path = "🩺️status/🦀️.rs"]
mod status;

pub use status::try_run as run_status;

#[cfg(unix)]
#[path = "🐚️unix/🦀️.rs"]
mod transport;

#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod transport;
