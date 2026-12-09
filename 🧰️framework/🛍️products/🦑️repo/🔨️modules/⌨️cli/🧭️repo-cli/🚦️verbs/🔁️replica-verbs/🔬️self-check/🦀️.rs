//! 🔬️ `repo replica self-check [--boot-seconds <s>]`: proves that this binary can be the daemon of a machine before it is installed or restarted into: every embedded text catalogue and schema is valid and two daemons boot on scratch directories and carry a file. The answer is one `SelfCheck` JSON line on stdout; the exit code is 0 when it holds and 1 when it does not. It never touches the real worktree, store or service entry.
//! @see ../../../../../🤝️shared-worktree/🛡️resilience/🧬️schema/🔣️.json `SelfCheck`

use super::{parse, Context};
use semio_framework_replica_daemon::selfcheck;
use std::time::Duration;

/// 🔬️ Runs the verb.
pub fn run(context: &mut Context<'_>, args: &[String]) -> Result<i32, String> {
    let parsed = parse("self-check", args)?;
    let seconds = parsed.values.get("--boot-seconds").map(|text| text.parse::<u64>().ok().filter(|value| *value > 0).ok_or_else(|| super::both("error.value", &[("option", "--boot-seconds".to_owned())]))).transpose()?.unwrap_or(60);
    let report = selfcheck::check(Duration::from_secs(seconds), context.cancelled);
    (context.write)(&report.to_value().to_string());
    Ok(i32::from(!report.ok))
}
