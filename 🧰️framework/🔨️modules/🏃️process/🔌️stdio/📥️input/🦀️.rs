//! 📥️ Bounded, cancellable input for standalone streaming process workers.

use std::io::{self, BufRead, Read};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::Duration;

/// 📥️ Receives pipe input while the foreground observes cancellation.
pub struct WorkerInput<'a> {
    cancelled: &'a dyn Fn() -> bool,
    recycle: SyncSender<Vec<u8>>,
    received: Receiver<io::Result<Vec<u8>>>,
    chunk: Vec<u8>,
    position: usize,
    ended: bool,
}

impl<'a> WorkerInput<'a> {
    /// 🚪️ Starts a reader with two reusable chunks of the requested size.
    pub fn stdin(size: usize, cancelled: &'a dyn Fn() -> bool) -> io::Result<Self> {
        if size == 0 { return Err(io::ErrorKind::InvalidInput.into()); }
        let (recycle, buffers) = mpsc::sync_channel::<Vec<u8>>(2);
        let (send, received) = mpsc::sync_channel(2);
        for _ in 0..2 {
            recycle.send(vec![0; size]).unwrap();
        }
        std::thread::Builder::new().name("repo-worker-input".into()).spawn(move || {
            let mut input = io::stdin().lock();
            for mut buffer in buffers {
                buffer.resize(size, 0);
                let result = input.read(&mut buffer).map(|count| {
                    buffer.truncate(count);
                    buffer
                });
                let final_chunk = result.as_ref().map_or(true, Vec::is_empty);
                if send.send(result).is_err() || final_chunk { break; }
            }
        })?;
        Ok(Self { cancelled, recycle, received, chunk: Vec::new(), position: 0, ended: false })
    }
}

/// 📩️ Receives one finite stdin request, stopping at its byte ceiling, deadline or cancellation.
pub fn read_stdin_prefix(ceiling: u64, limit: Duration, cancelled: &dyn Fn() -> bool) -> io::Result<Vec<u8>> {
    let start = std::time::Instant::now();
    let stopped = || cancelled() || start.elapsed() >= limit;
    let mut input = WorkerInput::stdin(16 * 1024, &stopped)?;
    let mut result = Vec::new();
    while (result.len() as u64) < ceiling {
        let chunk = input.fill_buf();
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        if start.elapsed() >= limit { return Err(io::ErrorKind::TimedOut.into()); }
        let chunk = chunk?;
        if chunk.is_empty() { break; }
        let count = (ceiling - result.len() as u64).min(chunk.len() as u64) as usize;
        result.extend_from_slice(&chunk[..count]);
        input.consume(count);
    }
    Ok(result)
}

impl BufRead for WorkerInput<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        while self.position == self.chunk.len() && !self.ended {
            if (self.cancelled)() { return Err(io::ErrorKind::Interrupted.into()); }
            if self.chunk.capacity() != 0 {
                self.position = 0;
                let _ = self.recycle.send(std::mem::take(&mut self.chunk));
            }
            match self.received.recv_timeout(Duration::from_millis(25)) {
                Ok(result) => {
                    self.chunk = result?;
                    self.position = 0;
                    self.ended = self.chunk.is_empty();
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::ErrorKind::BrokenPipe.into()),
            }
        }
        Ok(&self.chunk[self.position..])
    }

    fn consume(&mut self, amount: usize) {
        self.position += amount.min(self.chunk.len() - self.position);
    }
}

impl Read for WorkerInput<'_> {
    fn read(&mut self, mut output: &mut [u8]) -> io::Result<usize> {
        if output.is_empty() { return Ok(0); }
        let count = io::Write::write(&mut output, self.fill_buf()?)?;
        self.consume(count);
        Ok(count)
    }
}
