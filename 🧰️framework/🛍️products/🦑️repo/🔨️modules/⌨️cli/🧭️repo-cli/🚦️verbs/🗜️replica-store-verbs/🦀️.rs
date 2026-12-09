//! 🗜️ The verbs `snapshot`, `compact` and `compaction` of the native replica.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_replica_verbs::adapt;

#[path = "🗜️store-operations/🦀️.rs"]
pub mod store_operations;
#[path = "🧱️fleet-compaction/🦀️.rs"]
pub mod fleet_compaction;

/// 📸️ `repo replica snapshot`.
pub fn snapshot(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, store_operations::snapshot) }
/// 🗜️ `repo replica compact`.
pub fn compact(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, store_operations::compact) }
/// 🧱️ `repo replica compaction`.
pub fn compaction(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, fleet_compaction::run) }
