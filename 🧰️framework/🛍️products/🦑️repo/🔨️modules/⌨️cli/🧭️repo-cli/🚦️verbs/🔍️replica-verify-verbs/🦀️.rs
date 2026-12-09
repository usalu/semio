//! 🔍️ The verb `verify` of the native replica.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_replica_verbs::adapt;

#[path = "🔍️verify/🦀️.rs"]
pub mod verify;

/// 🔍️ `repo replica verify`.
pub fn verify(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, verify::run) }
