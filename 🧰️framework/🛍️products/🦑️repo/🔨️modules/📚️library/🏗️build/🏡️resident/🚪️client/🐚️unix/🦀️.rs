//! 🐚 Resident transport over a private Unix-domain socket.

use std::io::{self, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

unsafe extern "C" {
    fn getuid() -> u32;
    fn signal(sig: i32, handler: usize) -> usize;
}

pub(super) fn user_id() -> u32 { unsafe { getuid() } }

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
extern "C" fn interrupt(_: i32) { INTERRUPTED.store(true, Ordering::Relaxed); }

pub(super) struct Interrupt(usize);

impl Interrupt {
    pub(super) fn listen() -> io::Result<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        let previous = unsafe { signal(2, interrupt as *const () as usize) };
        if previous == usize::MAX { Err(io::Error::last_os_error()) } else { Ok(Self(previous)) }
    }

    pub(super) fn received(&self) -> bool { INTERRUPTED.swap(false, Ordering::Relaxed) }
}

impl Drop for Interrupt {
    fn drop(&mut self) { unsafe { signal(2, self.0); } }
}

pub(super) fn host_status(endpoint: PathBuf, wire: &[u8], deadline: Instant, interrupt: &Interrupt) -> io::Result<Option<serde_json::Value>> {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new().name("repo-host-status-connect".into()).spawn(move || {
        let _ = sender.send(UnixStream::connect(endpoint));
    })?;
    let mut stream = loop {
        let wait = super::status::remaining(deadline, interrupt)?;
        match receiver.recv_timeout(wait.min(Duration::from_millis(50))) {
            Ok(result) => break result?,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => return Ok(None),
        }
    };
    stream.set_write_timeout(Some(super::status::remaining(deadline, interrupt)?))?;
    if stream.write_all(wire).is_err() { return Ok(None); }
    stream.set_read_timeout(Some(Duration::from_millis(50)))?;
    super::status::read_reply(BufReader::new(stream), deadline, interrupt)
}
