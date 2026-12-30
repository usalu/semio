//! 📎️ Detached selected attachment page sink over native Save's staged-file owner.
use super::sink::{NativeDownloadSink, PreparedNativeDownload};
use std::{io, path::Path};

pub struct SelectedFileSink {
    sink: NativeDownloadSink, expected: u64, written: u64, page_limit: usize, terminal: bool, failed: bool,
}

impl SelectedFileSink {
    /// 📂️ Opens the native Save sink for the chosen path within the admitted bounds.
    pub fn create(path: &Path, expected: u64, maximum: u64, page_limit: usize, cancelled: &impl Fn() -> bool) -> io::Result<Self> {
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        if expected > maximum || page_limit == 0 { return Err(io::ErrorKind::InvalidInput.into()); }
        let sink = NativeDownloadSink::create(path, expected)?;
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        Ok(Self { sink, expected, written: 0, page_limit, terminal: false, failed: false })
    }

    /// 📦️ Writes one ordered bounded page and accepts exactly one empty terminal page.
    pub fn page(&mut self, data: &[u8], terminal: bool, cancelled: &impl Fn() -> bool) -> io::Result<()> {
        if self.failed || self.terminal { return Err(io::ErrorKind::BrokenPipe.into()); }
        if cancelled() { self.failed = true; return Err(io::ErrorKind::Interrupted.into()); }
        let next = u64::try_from(data.len()).ok().and_then(|n| self.written.checked_add(n));
        if data.len() > self.page_limit || terminal != data.is_empty() || next.is_none_or(|n| n > self.expected || terminal && n != self.expected) {
            self.failed = true; return Err(io::ErrorKind::InvalidData.into());
        }
        if let Err(error) = self.sink.write_page(data) { self.failed = true; return Err(error); }
        self.written = next.expect("validated page length");
        self.terminal = terminal;
        Ok(())
    }

    /// 🔒️ Closes a complete staged file for an external final authority check.
    pub fn prepare(self, cancelled: &impl Fn() -> bool) -> io::Result<PreparedNativeDownload> {
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        if self.failed || !self.terminal || self.written != self.expected { return Err(io::ErrorKind::InvalidData.into()); }
        let ready = self.sink.prepare()?;
        if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
        Ok(ready)
    }
}

/// 🗃️ Publishes only after the caller validates its captured authority and cancellation.
pub fn publish(ready: PreparedNativeDownload, authorized: bool, cancelled: &impl Fn() -> bool) -> io::Result<()> {
    if cancelled() { return Err(io::ErrorKind::Interrupted.into()); }
    if !authorized { return Err(io::ErrorKind::PermissionDenied.into()); }
    ready.commit()
}
