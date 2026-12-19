//! 🪟️ Keeps the admitted child inside its pre-enrolled Job Object through exit.
use super::{latest_stop, Observed, Stop};
use crate::windows_child::{ChildJob, configure_console};
use std::io;
use std::process::Command;

pub(super) fn run<T>(mut command: Command, stop: &impl Fn() -> Option<Stop>,
    started: impl FnOnce(&mut std::process::Child),
    reaped: impl FnOnce(&mut std::process::Child) -> io::Result<T>) -> io::Result<Observed<T>>
{
    configure_console(&mut command);
    super::super::session::tag(&mut command);
    if let Some(reason) = stop() { return Ok(Observed::BeforeStart(reason)); }
    let (mut child, job) = ChildJob::spawn(&mut command, false)?;
    started(&mut child);
    let (poll, _) = super::termination_waits();
    let mut reason = None;
    let mut stopped = false;
    loop {
        reason = latest_stop(reason, stop());
        let status = child.try_wait()?;
        if status.is_some() && job.active_processes()? == 0 {
            return Ok(Observed::Reaped { reason, observation: reaped(&mut child)? });
        }
        if !stopped && (status.is_some() || reason.is_some()) {
            job.terminate(130)?;
            stopped = true;
        }
        std::thread::sleep(poll);
    }
}
