//! 📣️ The verbs `conflicts` and `relocate` of the native replica.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_replica_verbs::adapt;

#[path = "📣️conflicts/🦀️.rs"]
pub mod conflicts;
#[path = "📍️relocate/🦀️.rs"]
pub mod relocate;

/// 📣️ `repo replica conflicts`.
pub fn conflicts(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, conflicts::run) }
/// 📍️ `repo replica relocate`.
pub fn relocate(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, relocate::relocate) }
