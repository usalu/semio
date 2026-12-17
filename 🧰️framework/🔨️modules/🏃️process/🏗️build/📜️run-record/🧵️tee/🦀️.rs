//! 🧵 Relays a child stream and drains the bytes queued when its owner exits.

use std::io::{self, Read, Write};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(unix)]
use std::os::fd::AsRawFd as Pipe;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle as Pipe;

#[cfg(unix)]
const POLL: Duration = Duration::from_millis(100);
#[cfg(windows)]
const POLL: Duration = Duration::from_millis(10);

/// 🧵️ Relays a child stream and records the exact forwarded bytes.
pub fn relay(pipe: impl Pipe + Read, sink: impl Write, exited: &AtomicBool, record: impl FnMut(&[u8])) -> io::Result<()> {
    relay_end(pipe, sink, exited, record).map(|_| ())
}

/// 🏁️ Records whether a relay observed EOF or reached its owner-exit drain boundary.
pub enum RelayEnd { Eof, OwnerExit }

/// 🔎️ Relays identical bytes while reporting the observed pipe boundary.
pub fn relay_end(mut pipe: impl Pipe + Read, mut sink: impl Write, exited: &AtomicBool, mut record: impl FnMut(&[u8])) -> io::Result<RelayEnd> {
    let mut buffer = [0; 8192];
    let mut final_bytes = None;
    loop {
        if final_bytes.is_none() && exited.load(Ordering::Acquire) {
            final_bytes = Some(available(&pipe)?);
        }
        let limit = match final_bytes {
            Some(0) => return Ok(RelayEnd::OwnerExit),
            Some(bytes) => bytes.min(buffer.len()),
            None if ready(&pipe)? => buffer.len(),
            None => continue,
        };
        let count = match pipe.read(&mut buffer[..limit]) {
            Ok(0) => return Ok(RelayEnd::Eof),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        record(&buffer[..count]);
        sink.write_all(&buffer[..count])?;
        sink.flush()?;
        if let Some(left) = &mut final_bytes { *left -= count; }
    }
}

/// 📡️ Installs and drains both output pipes around an already-owned command lifecycle.
pub fn drive(mut command:Command, run:impl FnOnce(Command)->i32, record:impl Fn(&[u8])+Sync)->io::Result<i32>{
    let (stdout,write_stdout)=io::pipe()?;
    let (stderr,write_stderr)=io::pipe()?;
    command.stdout(write_stdout).stderr(write_stderr);
    let exited=AtomicBool::new(false);
    let status=std::thread::scope(|scope|{
        scope.spawn(||relay(stdout,io::stdout(),&exited,&record));
        scope.spawn(||relay(stderr,io::stderr(),&exited,&record));
        let code=run(command);
        exited.store(true,Ordering::Release);
        code
    });
    Ok(status)
}

#[cfg(unix)]
fn ready(pipe: &impl Pipe) -> io::Result<bool> {
    #[repr(C)]
    struct PollFd { fd: i32, events: i16, returned: i16 }
    #[cfg(target_vendor = "apple")]
    type Count = u32;
    #[cfg(not(target_vendor = "apple"))]
    type Count = std::ffi::c_ulong;
    unsafe extern "C" { fn poll(fds: *mut PollFd, count: Count, timeout: i32) -> i32; }
    let mut descriptor = PollFd { fd: pipe.as_raw_fd(), events: 1, returned: 0 };
    if unsafe { poll(&mut descriptor, 1, POLL.as_millis() as i32) } >= 0 { return Ok(descriptor.returned != 0); }
    let error = io::Error::last_os_error();
    if error.kind() == io::ErrorKind::Interrupted { Ok(false) } else { Err(error) }
}

#[cfg(unix)]
fn available(pipe: &impl Pipe) -> io::Result<usize> {
    #[cfg(target_vendor = "apple")]
    const FIONREAD: std::ffi::c_ulong = 0x4004_667f;
    #[cfg(not(target_vendor = "apple"))]
    const FIONREAD: std::ffi::c_ulong = 0x541b;
    unsafe extern "C" { fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32; }
    let mut bytes = 0i32;
    loop {
        if unsafe { ioctl(pipe.as_raw_fd(), FIONREAD, &mut bytes as *mut i32) } == 0 { return Ok(bytes.max(0) as usize); }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted { return Err(error); }
    }
}

#[cfg(windows)]
fn available(pipe: &impl Pipe) -> io::Result<usize> {
    use std::{ffi::c_void, ptr::null_mut};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn PeekNamedPipe(pipe: *mut c_void, buffer: *mut c_void, buffer_size: u32, read: *mut u32, available: *mut u32, left: *mut u32) -> i32;
    }
    let mut bytes = 0;
    if unsafe { PeekNamedPipe(pipe.as_raw_handle(), null_mut(), 0, null_mut(), &mut bytes, null_mut()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(bytes as usize)
}

#[cfg(windows)]
fn ready(pipe: &impl Pipe) -> io::Result<bool> {
    if available(pipe)? > 0 { return Ok(true); }
    std::thread::sleep(POLL);
    Ok(false)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// 🧪️ Shared vector `pump-vector.json`: a child writing far above the pipe buffer to both streams ends with exit 0 and every byte on its own stream.
    /// @see ../🧪️tests/pump-vector.json
    #[test]
    fn the_pump_drains_both_streams_completely_far_above_the_pipe_buffer() {
        let vector: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/pump-vector.json")).unwrap();
        for case in vector["cases"].as_array().unwrap() {
            let (bytes, out, err) = (case["bytes"].as_u64().unwrap(), case["stdout"].as_str().unwrap(), case["stderr"].as_str().unwrap());
            let (stdout, write_stdout) = io::pipe().unwrap();
            let (stderr, write_stderr) = io::pipe().unwrap();
            let mut command = Command::new("sh");
            command.args(["-c", &format!("head -c {bytes} /dev/zero | tr '\\0' {out} & head -c {bytes} /dev/zero | tr '\\0' {err} >&2 & wait")]).stdout(write_stdout).stderr(write_stderr);
            let exited = AtomicBool::new(false);
            let (seen_out, seen_err) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()));
            let (mut total_out, mut total_err) = (Vec::new(), Vec::new());
            let status = std::thread::scope(|scope| {
                scope.spawn(|| relay(stdout, &mut total_out, &exited, |chunk| seen_out.lock().unwrap().extend_from_slice(chunk)));
                scope.spawn(|| relay(stderr, &mut total_err, &exited, |chunk| seen_err.lock().unwrap().extend_from_slice(chunk)));
                let status = command.spawn().and_then(|mut child| { drop(command); child.wait() }).unwrap();
                exited.store(true, Ordering::Release);
                status
            });
            assert_eq!(status.code(), Some(case["exit"].as_i64().unwrap() as i32), "{}", case["name"]);
            assert_eq!(total_out.len() as u64, bytes, "{}", case["name"]);
            assert_eq!(total_err.len() as u64, bytes, "{}", case["name"]);
            assert!(total_out.iter().all(|byte| *byte == out.as_bytes()[0]) && total_err.iter().all(|byte| *byte == err.as_bytes()[0]));
            assert_eq!((seen_out.lock().unwrap().len(), seen_err.lock().unwrap().len()), (total_out.len(), total_err.len()));
        }
    }
}
