//! 🐧️ Pins the POSIX group identity until the admitted child tree is drained.
use super::{latest_stop, Observed, Stop};
use std::io;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::sync::{Condvar, Mutex};
use std::time::Instant;

const SIGINT: i32 = 2;
const SIGTERM: i32 = 15;
const SIGKILL: i32 = 9;
#[cfg(target_os = "macos")]
const WNOWAIT: i32 = 0x20;
#[cfg(target_os = "linux")]
const WNOWAIT: i32 = 0x01000000;

unsafe extern "C" {
    fn setsid() -> i32;
    fn kill(pid: i32, signal: i32) -> i32;
    fn waitid(kind: i32, id: u32, info: *mut std::ffi::c_void, options: i32) -> i32;
}

fn wait_without_reaping(pid: u32) -> io::Result<()> {
    #[repr(C, align(16))]
    struct SignalInfo([u8; 256]);
    loop {
        let mut info = SignalInfo([0; 256]);
        if unsafe { waitid(1, pid, (&mut info as *mut SignalInfo).cast(), 4 | WNOWAIT) } == 0 { return Ok(()); }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted { return Err(error); }
    }
}

pub(super) fn run<T>(mut command: Command, stop: &impl Fn() -> Option<Stop>,
    started: impl FnOnce(&mut std::process::Child),
    reaped: impl FnOnce(&mut std::process::Child) -> io::Result<T>) -> io::Result<Observed<T>>
{
    #[cfg(target_os = "linux")]
    std::fs::read_dir("/proc")?;
    super::super::session::tag(&mut command);
    super::super::session::sweep_before(&command);
    unsafe { command.pre_exec(|| if setsid() >= 0 { Ok(()) } else { Err(io::Error::last_os_error()) }); }
    if let Some(reason) = stop() { return Ok(Observed::BeforeStart(reason)); }
    let mut child = command.spawn()?;
    started(&mut child);
    let pid = child.id();
    let group = i32::try_from(pid).expect("POSIX process identifier");
    let _sentinel = super::super::session::Sentinel::arm(group);
    let (poll, grace) = super::termination_waits();
    let exit = Mutex::new(None);
    let wake = Condvar::new();
    let terminal = std::thread::scope(|scope| {
        scope.spawn(|| {
            let terminal = wait_without_reaping(pid);
            *exit.lock().expect("child exit lock") = Some(terminal);
            wake.notify_one();
        });
        let mut reason = None;
        let mut stopping = None;
        let mut forced = false;
        let mut state = exit.lock().expect("child exit lock");
        loop {
            if let Some(Err(error)) = state.as_ref() {
                return Err(io::Error::new(error.kind(), error.to_string()));
            }
            reason = latest_stop(reason, stop());
            let root_exited = state.is_some();
            if root_exited && group_empty(group).unwrap_or(false) { return Ok(reason); }
            if stopping.is_none() && (reason.is_some() || root_exited) {
                let signal = if reason == Some(Stop::Interrupt) { SIGINT } else { SIGTERM };
                unsafe { kill(-group, signal); }
                stopping = Some(Instant::now() + grace);
            }
            if stopping.is_some_and(|deadline| Instant::now() >= deadline) && !forced {
                unsafe { kill(-group, SIGKILL); }
                forced = true;
            }
            state = wake.wait_timeout(state, poll).expect("child exit lock").0;
        }
    });
    let reason = match terminal {
        Ok(reason) => reason,
        Err(error) => {
            unsafe { kill(-group, SIGKILL); }
            let _ = child.wait();
            return Err(error);
        }
    };
    Ok(Observed::Reaped { reason, observation: reaped(&mut child)? })
}

#[cfg(target_os = "linux")]
fn group_empty(group: i32) -> io::Result<bool> {
    unsafe extern "C" { fn getpgid(pid: i32) -> i32; }
    for entry in std::fs::read_dir("/proc")? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|name| name.parse::<i32>().ok()) else { continue; };
        if pid == group || unsafe { getpgid(pid) } != group { continue; }
        let stat = match std::fs::read(entry.path().join("stat")) {
            Ok(stat) => stat,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let Some(end) = stat.iter().rposition(|byte| *byte == b')') else { return Ok(false); };
        let state = stat[end + 1..].iter().copied().find(|byte| !byte.is_ascii_whitespace());
        if !matches!(state, Some(b'Z' | b'X' | b'x')) { return Ok(false); }
    }
    Ok(true)
}

#[cfg(target_os = "macos")]
fn group_empty(group: i32) -> io::Result<bool> {
    use std::{ffi::c_void, mem::{size_of, size_of_val}};
    const PROC_PGRP_ONLY: u32 = 2;
    const SHORT_BSD: i32 = 13;
    const ZOMBIE: u32 = 5;
    unsafe extern "C" {
        fn proc_listpids(kind: u32, info: u32, buffer: *mut c_void, byte_len: i32) -> i32;
        fn proc_pidinfo(pid: i32, flavor: i32, arg: u64, buffer: *mut c_void, byte_len: i32) -> i32;
        fn getpgid(pid: i32) -> i32;
    }
    let mut members = vec![0i32; 32];
    loop {
        let bytes = i32::try_from(members.len() * size_of::<i32>()).map_err(io::Error::other)?;
        let copied = unsafe { proc_listpids(PROC_PGRP_ONLY, group as u32, members.as_mut_ptr().cast(), bytes) };
        if copied < 0 { return Err(io::Error::last_os_error()); }
        if copied == bytes { members.resize(members.len() * 2, 0); continue; }
        members.truncate(copied as usize / size_of::<i32>());
        break;
    }
    for pid in members.into_iter().filter(|pid| *pid > 0 && *pid != group) {
        let mut words = [0u32; 32];
        let copied = unsafe { proc_pidinfo(pid, SHORT_BSD, 0, words.as_mut_ptr().cast(), size_of_val(&words) as i32) };
        if copied == 0 {
            if unsafe { getpgid(pid) } == group { return Ok(false); }
            continue;
        }
        if words[2] == group as u32 && words[3] != ZOMBIE { return Ok(false); }
    }
    Ok(true)
}
