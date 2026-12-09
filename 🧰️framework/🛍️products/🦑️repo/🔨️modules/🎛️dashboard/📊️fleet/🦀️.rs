//! 📊️ The fleet behind the dashboard's Fleet window: the request that names a range and an origin, the compact snapshot
//! that answers it and the reader that builds the snapshot from the shared store (`origins/<origin>/ready.json`,
//! `addresses.json`, `memory.json` and the multi-resolution rings below `metrics/`). The numbers that decide what a row
//! is live in the schema; this crate reads the rings only through the metrics reader and never writes into the store.
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/📊️fleet/🔣️.json
//! @see 🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🦀️.rs

#[path = "📐️model/🦀️.rs"]
pub mod model;

#[path = "📂️store/🦀️.rs"]
pub mod store;

pub use semio_framework_repo_fleet_readiness as readiness;

pub use model::{Detail, Freshness, Group, HostName, Point, Policy, Range, Ready, Request, Row, Scope, Series, SeriesKind, Snapshot, StatusFailure, StatusView, StoreState, Totals};
pub use store::{metric_label, metric_supported, metric_unit, origins_directory, read_snapshot, read_snapshot_with, read_snapshot_with_control, Reader};

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
// #endregion 🔖️Tests

#[path = "🧾️observation/🦀️.rs"]
pub mod observation;

#[path = "../../🤝️shared-worktree/🔁️replica/🌊️backlog/🧊️observations/🦀️.rs"]
pub mod journal_observations;

#[path = "../../🤝️shared-worktree/🧊️observations/🦀️.rs"]
pub mod physical_observations;

#[path = "../../🤝️shared-worktree/🩺️attest/🌳️views/📊️counts/🦀️.rs"]
pub mod replica_views;

#[path = "../../🤝️shared-worktree/📒️journal/🧊️span-witness/🦀️.rs"]
pub mod journal_span;

#[path = "../../📚️library/🏗️build/🏥️compile-health/📥️read/🦀️.rs"]
pub mod compile_health;

#[path = "../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🦀️.rs"]
pub mod workers;

#[path = "../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🦀️.rs"]
pub mod remote_arguments;

#[path = "../../📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🦀️.rs"]
pub mod remote_placement;

/// 🩺️ Binds the fleet status source to its owning native repository executable.
pub fn configure_reader(command: &mut std::process::Command, executable: &std::path::Path) {
    command.env("SEMIO_FLEET_NATIVE_READER", executable)
        .env("SEMIO_FLEET_NATIVE_GAPS", "1")
        .env("SEMIO_FLEET_SHARE_ATTESTATIONS", "1")
        .env("SEMIO_FLEET_JOURNAL_WITNESSES", "1")
        .env("SEMIO_FLEET_NATIVE_ENRICHMENT", "2")
        .env("SEMIO_FLEET_NATIVE_MEMORY", "1")
        .env("SEMIO_FLEET_NATIVE_KEYS", "adaptive")
        .env("SEMIO_FLEET_NATIVE_WORKER_REPORT", "1");
}
