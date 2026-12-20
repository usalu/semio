//! 🐚 Resident transport over a private Unix-domain socket.

use std::io::{self, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::status::{self, StatusReply};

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

    pub(super) fn received(&self) -> bool { INTERRUPTED.load(Ordering::Relaxed) }

    pub(super) fn finish(self) -> bool {
        drop(self);
        INTERRUPTED.load(Ordering::Relaxed)
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) { unsafe { signal(2, self.0); } }
}

pub(super) fn open_held(endpoint: &Path, deadline: Instant, interrupt: &Interrupt) -> io::Result<UnixStream> {
    status::remaining(deadline, interrupt)?;
    let socket = endpoint.to_owned();
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    std::thread::Builder::new().name("repo-host-connect".into()).spawn(move || {
        let _ = sender.send(UnixStream::connect(socket));
    })?;
    loop {
        let wait = status::remaining(deadline, interrupt)?;
        match receiver.recv_timeout(wait.min(Duration::from_millis(50))) {
            Ok(result) => return result,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => return Err(io::Error::from(io::ErrorKind::ConnectionReset)),
        }
    }
}

pub(super) fn still_held(stream: &mut UnixStream) -> io::Result<bool> {
    stream.set_nonblocking(true)?;
    match stream.read(&mut [0u8; 1]) {
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(true),
        Ok(_) => Ok(false),
        Err(error) => Err(error),
    }
}

pub(super) fn host_status(endpoint: &Path, wire: &[u8], deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<Option<serde_json::Value>> {
    let mut stream = open_held(endpoint, deadline, interrupt)?;
    stream.set_write_timeout(Some(status::remaining(deadline, interrupt)?))?;
    if stream.write_all(wire).is_err() { return Ok(None); }
    stream.set_read_timeout(Some(Duration::from_millis(50)))?;
    status::read_reply(BufReader::new(stream), deadline, interrupt, selection)
}
