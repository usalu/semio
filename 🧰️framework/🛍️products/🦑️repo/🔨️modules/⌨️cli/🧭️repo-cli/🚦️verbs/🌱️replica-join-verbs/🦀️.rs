//! 🌱️ The verbs `seed` and `join` of the native replica, and the adoption of an existing repository (`join --adopt`).

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_replica_verbs::adapt;

#[path = "🌱️seed-join/🦀️.rs"]
pub mod seed_join;
#[path = "🧲️adopt/🦀️.rs"]
pub mod adopt;

/// 🌱️ `repo replica seed`.
pub fn seed(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, seed_join::seed) }
/// 🧳️ `repo replica join`.
pub fn join(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, seed_join::join) }
