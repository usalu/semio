//! 🌱 Owns one supplemental compiler reservation for the lifetime of its caller’s input stream.
use super::{inheritance::with_growth_parent, CommandScope, GatePolicy, Prepared, ScopedOutcome, Session};
use semio_framework_capacity_ledger::{BorrowedAdmission, Stop};
use semio_framework_capacity_run_request::Request;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, atomic::{AtomicU8, Ordering}};
use std::time::Duration;

/// 🌱 Serves a verified physical reservation until the calling compiler releases its pipe.
pub fn serve(
    argv: &[OsString], cwd: &Path, directory: &Path, gate: &GatePolicy,
    parent: Option<&str>, plan: Option<&str>, interrupted: &(dyn Fn() -> bool + Sync),
    acquire: impl FnOnce(&Prepared, Option<&Session>, Option<&BorrowedAdmission>, &(dyn Fn() -> bool + Sync), &dyn Fn(&CommandScope<'_>) -> i32) -> Result<i32,String>,
) -> Result<i32,String> {
    let [id, extra, floor, session_args @ ..] = argv else { return Err("invalid growth operands".into()) };
    let id = id.to_str().ok_or("invalid growth ID")?;
    let integer = |word: &OsString| word.to_str().filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u64>().ok()).ok_or("invalid growth amount");
    let session = match session_args {
        [] => None,
        [address, weight] => Some(Session::new(address.to_str().ok_or("invalid growth session")?, integer(weight)?)
            .map_err(|error| format!("{error:?}"))?),
        _ => return Err("invalid growth session operands".into()),
    };
    if parent.is_none() && plan.is_some() { return Err("growth plan has no parent grant".into()); }
    let extra = integer(extra)?;
    let floor = integer(floor)?;
    if extra == 0 && (parent.is_none_or(|parent| parent == id) || floor != 0 || !(8..=32).contains(&id.len())
        || !id.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')))
    { return Err("unavailable fixed rebuild scope".into()); }
    let prepared = if extra == 0 { None } else {
        let request = Request::supplemental(id, parent, extra, floor).map_err(|e| e.to_string())?;
        let mut command = std::process::Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
        command.current_dir(cwd);
        Some(Prepared::for_tool(request, &command).map_err(|e| e.to_string())?)
    };
    let input = Arc::new(AtomicU8::new(0));
    let reader = Arc::clone(&input);
    let owner = std::thread::current();
    std::thread::Builder::new().name("capacity-growth-release".into()).spawn(move || {
        let end = match std::io::stdin().lock().read(&mut [0]) { Ok(0) => 1, _ => 2 };
        reader.store(end, Ordering::Release);
        owner.unpark();
    }).map_err(|e| e.to_string())?;
    let published = std::sync::atomic::AtomicBool::new(false);
    let withdrawn = || input.load(Ordering::Acquire) != 0 && !published.load(Ordering::Acquire);
    let hold = |scope: &CommandScope<'_>, ancestor: Option<&CommandScope<'_>>| {
        let Ok(booked) = scope.reserved_megabytes() else { return 1 };
        let megabytes = if extra == 0 { 0 } else { booked };
        if withdrawn() { return 130; }
        let mut stdout = std::io::stdout().lock();
        if writeln!(stdout, "{}", serde_json::json!({"id":id, "megabytes":megabytes})).and_then(|_|stdout.flush()).is_err() { return 1; }
        published.store(true, Ordering::Release);
        let mut notified = false;
        loop {
            match input.load(Ordering::Acquire) { 0 => {}, 1 => return 0, _ => return 2 }
            if let Some(reason) = ancestor.and_then(CommandScope::stop).or_else(||scope.stop()) {
                if !notified {
                    let reason = match reason { Stop::Interrupt => "interrupted", Stop::Preempted => "preempted", Stop::Terminate => "terminated" };
                    let notice = serde_json::json!({"id":id, "stop":reason});
                    let _ = writeln!(stdout, "{notice}").and_then(|_| stdout.flush());
                    notified = true;
                }
            }
            std::thread::park_timeout(gate.poll.min(Duration::from_millis(100)));
        }
    };
    let run = |parent: Option<&BorrowedAdmission>, ancestor: Option<&CommandScope<'_>>| {
        let stop = || interrupted() || withdrawn() || ancestor.is_some_and(|scope| scope.stop().is_some());
        let prepared = prepared.as_ref().ok_or("missing supplemental request")?;
        acquire(prepared, session.as_ref(), parent, &stop, &|scope| hold(scope, ancestor))
    };
    if let Some(parent) = parent {
        let stop = || (interrupted() || withdrawn()).then_some(Stop::Interrupt);
        match with_growth_parent(directory, gate, parent, plan, &stop, |parent, scope| {
            if extra != 0 { return run(Some(parent), Some(scope)); }
            if !parent.is_fixed_rebuild_scope() { return Err("unavailable fixed rebuild scope".into()); }
            Ok(hold(scope, None))
        })
            .map_err(|error| format!("{error:?}"))? {
            ScopedOutcome::Completed(result) => result,
            ScopedOutcome::Stopped(code) => Ok(code),
        }
    } else { run(None, None) }
}
