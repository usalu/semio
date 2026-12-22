//! 🔗️ Exchanges one published Run identity over a private inherited output channel.

use super::{RunOwner, policy, receipt::id_pid};
use serde_json::{Value, json};
use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

pub const RUN_CHANNEL_ENV: &str = "SEMIO_REPO_RUN_CHANNEL";
pub const RUN_CHANNEL_FRAME_BYTES: usize = 256;

static CHANNEL: OnceLock<Mutex<Option<File>>> = OnceLock::new();

/// 🪢️ Adopts the inherited output once in the effective Repo executable.
///
/// # Safety
/// Call during single-threaded startup, before other code can use the process environment.
pub unsafe fn adopt_launch_channel() {
    let Some(value) = std::env::var_os(RUN_CHANNEL_ENV) else { return };
    unsafe { std::env::remove_var(RUN_CHANNEL_ENV); }
    let Some(handle) = value.to_str() else { return };
    if let Some(file) = take_inherited(handle) { let _ = CHANNEL.set(Mutex::new(Some(file))); }
}

pub(super) fn announce(id: &str, owner: RunOwner) {
    let Some(slot) = CHANNEL.get() else { return };
    let Some(mut output) = slot.lock().ok().and_then(|mut slot| slot.take()) else { return };
    let frame = frame(id, owner);
    if frame.len() <= RUN_CHANNEL_FRAME_BYTES { let _ = output.write_all(&frame); }
}

fn frame(id: &str, owner: RunOwner) -> Vec<u8> {
    let mut bytes = json!({
        "version": policy()["version"], "id": id, "pid": owner.pid,
        "startedAtMs": owner.started_at_ms, "bootAtMs": owner.boot_at_ms,
    }).to_string().into_bytes();
    bytes.push(b'\n');
    bytes
}

/// 🪪️ Validates an entire frame against the independently observed owner of the launch.
pub fn launched_run_id(frame: &[u8], expected: RunOwner) -> Option<String> {
    if frame.len() > RUN_CHANNEL_FRAME_BYTES { return None; }
    let body = frame.strip_suffix(b"\n")?;
    if body.contains(&b'\n') || body.contains(&b'\r') { return None; }
    let record: Value = serde_json::from_slice(body).ok()?;
    if record.as_object()?.len() != 5 || record["version"] != policy()["version"]
        || record["pid"].as_u64() != Some(expected.pid)
        || record["startedAtMs"].as_u64() != Some(expected.started_at_ms)
        || record["bootAtMs"].as_u64() != Some(expected.boot_at_ms)
    {
        return None;
    }
    let id = record["id"].as_str()?;
    (id_pid(id)? == expected.pid).then(|| id.to_owned())
}

#[cfg(unix)]
fn take_inherited(value: &str) -> Option<File> {
    use std::mem::ManuallyDrop;
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    use std::os::unix::io::FromRawFd;
    unsafe extern "C" { fn fcntl(fd: i32, command: i32, ...) -> i32; }
    let (fd, identity) = value.split_once(':')?;
    let (device, inode) = identity.split_once(':')?;
    let fd = fd.parse::<i32>().ok().filter(|fd| *fd > 2)?;
    let device = device.parse::<u64>().ok()?;
    let inode = inode.parse::<u64>().ok().filter(|inode| *inode != 0)?;
    const F_GETFD: i32 = 1;
    const F_SETFD: i32 = 2;
    const FD_CLOEXEC: i32 = 1;
    let flags = unsafe { fcntl(fd, F_GETFD) };
    if flags < 0 || flags & FD_CLOEXEC != 0 { return None; }
    let file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
    let observed = file.metadata().ok()?;
    if !observed.file_type().is_fifo() || observed.dev() != device || observed.ino() != inode
        || unsafe { fcntl(fd, F_SETFD, flags | FD_CLOEXEC) } < 0
    {
        return None;
    }
    Some(ManuallyDrop::into_inner(file))
}

#[cfg(windows)]
fn take_inherited(value: &str) -> Option<File> {
    use std::os::windows::io::{FromRawHandle, RawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileType(handle: RawHandle) -> u32;
        fn GetNamedPipeServerProcessId(pipe: RawHandle, process: *mut u32) -> i32;
        fn GetHandleInformation(handle: RawHandle, flags: *mut u32) -> i32;
        fn SetHandleInformation(handle: RawHandle, mask: u32, flags: u32) -> i32;
    }
    let (raw, origin) = value.split_once(':')?;
    let handle = raw.parse::<usize>().ok()? as RawHandle;
    let origin = origin.parse::<u32>().ok().filter(|pid| *pid > 0)?;
    const FILE_TYPE_PIPE: u32 = 3;
    const INHERIT: u32 = 1;
    let mut flags = 0;
    let mut server = 0;
    if handle.is_null() || unsafe { GetFileType(handle) } != FILE_TYPE_PIPE
        || unsafe { GetNamedPipeServerProcessId(handle, &mut server) } == 0 || server != origin
        || unsafe { GetHandleInformation(handle, &mut flags) } == 0 || flags & INHERIT == 0
        || unsafe { SetHandleInformation(handle, INHERIT, 0) } == 0
    {
        return None;
    }
    Some(unsafe { File::from_raw_handle(handle) })
}

#[cfg(not(any(unix, windows)))]
fn take_inherited(_: &str) -> Option<File> { None }

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_agent_sessions::{number, rows, text};

    #[test]
    fn complete_frame_requires_the_launched_process() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/launch-announcements.json")).unwrap();
        let owner = RunOwner {
            pid: number(&cases["pid"]),
            started_at_ms: number(&cases["startedAtMs"]),
            boot_at_ms: number(&cases["bootAtMs"]),
        };
        for row in rows(&cases["cases"]) {
            let frame = text(&row["frame"]).as_bytes();
            assert_eq!(launched_run_id(frame, owner).is_some(), row["expected"] == true, "{row}");
        }
        let id = "20261220T213500000Z-42-a1b2c3";
        assert_eq!(launched_run_id(&frame(id, owner), owner).as_deref(), Some(id));
    }
}
