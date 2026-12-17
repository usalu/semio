//! 🔎️ Observes scheduler inputs only while a short, authenticated capacity scope is held.

use super::{Launch, admission, owned, request};
use super::super::supervisor;
use semio_framework_repo_scheduler_identity as identity;
use std::{ffi::OsString, io, path::Path, time::{Duration, Instant}};

pub(super) enum Fingerprint {
    Ready(String),
    Stopped(i32),
}

pub(super) fn observe(
    directory: &Path,
    executable: &Path,
    prepared: &request::Prepared,
    gate: &admission::GatePolicy,
    session: &admission::Session,
    german: bool,
    ticket: &str,
    stopped: &(dyn Fn() -> bool + Sync),
) -> Result<Fingerprint, String> {
    if stopped() { return Ok(Fingerprint::Stopped(130)); }
    let asked = match prepared.reservation {
        request::ReservationMode::Exact { memory, .. } => Some(memory),
        request::ReservationMode::Policy => None,
    };
    let unresolved = || format!("unresolved:{ticket}");
    let Some(megabytes) = identity::fingerprint_reservation(asked) else {
        return Ok(Fingerprint::Ready(unresolved()));
    };
    let args = [OsString::from(format!("--memory={megabytes}")), "--class=interactive".into(),
        "--".into(), executable.as_os_str().to_owned()];
    let planned = request::prepare(&args, prepared.cwd(), &supervisor::identifiers().0, None, gate.request_policy())
        .map_err(|error| error.to_string())?;
    let mut observation = None;
    let read = |scope: &admission::CommandScope<'_>| {
        let mut last = Instant::now();
        observation = Some(identity::fingerprint(prepared.cwd(), ticket, megabytes, scope.reserved_megabytes().ok(), &|| scope.stop().is_some(), &mut |count| {
            if last.elapsed() >= Duration::from_secs(2) {
                if german { eprintln!("{count} Eingaben gelesen"); } else { eprintln!("Read {count} inputs"); }
                last = Instant::now();
            }
        }));
        0
    };
    let launch = Launch::Capture { observe: Box::new(read), history: None, session: Some(session), parent: None };
    let code = semio_framework_repo_profile::phase("capacity.native.fingerprint", None,
        || owned(directory, &planned, gate, german, launch, stopped, &|| Ok(())))?;
    if code != 0 { return Ok(Fingerprint::Stopped(code)); }
    match observation {
        Some(Ok(value)) => Ok(Fingerprint::Ready(value.unwrap_or_else(unresolved))),
        Some(Err(error)) if error.kind() == io::ErrorKind::Interrupted => Ok(Fingerprint::Stopped(130)),
        Some(Err(error)) => Err(error.to_string()),
        None => Ok(Fingerprint::Ready(unresolved())),
    }
}
