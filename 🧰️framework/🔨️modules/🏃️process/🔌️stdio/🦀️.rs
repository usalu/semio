//! 🔌️ Cancellable output for standalone process workers.

#[path = "📥️input/🦀️.rs"]
mod input;
pub use input::{read_stdin_prefix, WorkerInput};
#[cfg(unix)]
pub use input::StdinPrelude;

use std::fs::File;
use std::io::{self, Write};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::Duration;

#[cfg(unix)]
fn duplicate_output(stderr: bool) -> io::Result<File> {
    use std::os::fd::AsFd;
    if stderr { io::stderr().as_fd().try_clone_to_owned() }
    else { io::stdout().as_fd().try_clone_to_owned() }.map(File::from)
}

#[cfg(windows)]
fn duplicate_output(stderr: bool) -> io::Result<File> {
    use std::os::windows::io::AsHandle;
    if stderr { io::stderr().as_handle().try_clone_to_owned() }
    else { io::stdout().as_handle().try_clone_to_owned() }.map(File::from)
}

#[cfg(not(any(unix, windows)))]
fn duplicate_output(_: bool) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

/// 📤️ Confirms physical writes while the foreground observes cancellation.
pub struct WorkerOutput<'a> {
    cancelled: &'a dyn Fn() -> bool,
    requests: SyncSender<Vec<u8>>,
    replies: Receiver<io::Result<Vec<u8>>>,
    buffer: Option<Vec<u8>>,
}

impl<'a> WorkerOutput<'a> {
    /// 🚪️ Opens a private output handle for the duration of a worker invocation.
    pub fn stdout(cancelled: &'a dyn Fn() -> bool) -> io::Result<Self> {
        Self::open(false, cancelled)
    }

    /// 📣️ Writes the command's diagnostic stream with the same cancellation as stdout.
    pub fn stderr(cancelled: &'a dyn Fn() -> bool) -> io::Result<Self> {
        Self::open(true, cancelled)
    }

    fn open(stderr: bool, cancelled: &'a dyn Fn() -> bool) -> io::Result<Self> {
        let mut target = duplicate_output(stderr)?;
        let (requests, chunks) = mpsc::sync_channel::<Vec<u8>>(1);
        let (respond, replies) = mpsc::sync_channel(1);
        std::thread::Builder::new().name("repo-worker-output".into()).spawn(move || {
            for mut chunk in chunks {
                let written = target.write_all(&chunk).map(|()| { chunk.clear(); chunk });
                let failed = written.is_err();
                if respond.send(written).is_err() || failed { break; }
            }
        })?;
        Ok(Self { cancelled, requests, replies, buffer: Some(Vec::new()) })
    }

    /// 📨️ Transfers an owned finite response without copying its contents.
    pub fn send(mut self, bytes: Vec<u8>) -> io::Result<()> {
        self.transfer(bytes)
    }

    fn transfer(&mut self, bytes: Vec<u8>) -> io::Result<()> {
        self.buffer = None;
        self.requests.send(bytes).map_err(|_| io::ErrorKind::BrokenPipe)?;
        loop {
            match self.replies.recv_timeout(Duration::from_millis(25)) {
                Ok(result) => { self.buffer = Some(result?); return Ok(()); }
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::ErrorKind::BrokenPipe.into()),
                Err(mpsc::RecvTimeoutError::Timeout) if (self.cancelled)() => return Err(io::Error::other("output cancelled")),
                Err(mpsc::RecvTimeoutError::Timeout) => (),
            }
        }
    }
}

impl Write for WorkerOutput<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut chunk = self.buffer.take().ok_or(io::ErrorKind::BrokenPipe)?;
        chunk.extend_from_slice(bytes);
        self.transfer(chunk)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.buffer.as_ref().map(|_| ()).ok_or(io::ErrorKind::BrokenPipe.into())
    }
}
