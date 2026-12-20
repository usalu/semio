//! 🥾️ Holds the native process tree while minting custody for a serve launch.

use super::{stop::Receipt, NAME};
use semio_framework_process_owned_child::{run_observed, Observed, Stop};
use std::cell::Cell;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::process::{Child, ChildStderr, ChildStdout, Command, ExitStatus};

#[path = "📬️ingress/🦀️.rs"]
mod ingress;
pub(super) use ingress::worker::{launch_current, selected as is_worker, try_run as try_run_worker, Launch};

#[path = "📓️journal/🦀️.rs"]
mod journal;
pub(super) use journal::{observe_generation, prepare_root, request_stop, retire_generation, run_journaled, Generation, Monitoring};

/// 📡️ The child streams granted to the serve reporter while the native reaper retains the child.
pub(super) struct Streams {
    pub stdout: Option<ChildStdout>,
    pub stderr: Option<ChildStderr>,
}

/// 🛡️ Mints custody from the owned Child before publishing it. The native reaper settles the entire tree on failure.
pub(super) fn run(
    name: &str, command: Command, stop: &impl Fn() -> Option<Stop>,
    publish: impl FnOnce(Receipt, Streams) -> io::Result<()>,
) -> io::Result<Observed<ExitStatus>> {
    if !NAME.is_match(name) { return Err(io::Error::new(io::ErrorKind::InvalidInput, "Valid serve name required")); }
    let reject = Cell::new(false);
    let mut failure = None;
    let requested = || if reject.get() { Some(Stop::Terminate) } else { stop() };
    let settled = run_observed(command, &requested, |child| {
        let published = catch_unwind(AssertUnwindSafe(|| {
            let receipt = Receipt::capture(name, child)?;
            let streams = Streams { stdout: child.stdout.take(), stderr: child.stderr.take() };
            publish(receipt, streams)
        })).unwrap_or_else(|_| Err(io::Error::other("Serve custody publication failed")));
        if let Err(error) = published {
            failure = Some(error);
            reject.set(true);
        }
    }, Child::wait)?;
    match failure { Some(error) => Err(error), None => Ok(settled) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
