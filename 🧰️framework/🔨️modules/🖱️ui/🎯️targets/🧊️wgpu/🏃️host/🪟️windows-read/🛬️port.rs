//! 🛬️ Source-funded Windows clipboard helper transport.
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::sync::OnceLock;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use super::{ABSENT, TEXT};
use super::super::{BoundedClipboardReadPort, ClipboardReadProgress};

#[path = "🚰️pipe.rs"]
mod pipe;
use pipe::ChildPipe;

pub const WINDOWS_CLIPBOARD_READ_FLAG: &str = "--semio-native-clipboard-read";
static HELPER: OnceLock<Vec<u16>> = OnceLock::new();

/// 🧭 Registers the renderer executable that recognizes the isolated helper entrypoint.
pub fn configure_native_clipboard_helper() -> io::Result<()> {
    let path = std::env::current_exe()?;
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.is_empty() || wide.contains(&0) || wide.contains(&(b'"' as u16)) || wide.len() > 32700 {
        return Err(io::Error::other("invalid clipboard helper executable path"));
    }
    wide.push(0);
    let _ = HELPER.set(wide);
    Ok(())
}

pub fn clipboard_helper_available() -> bool { HELPER.get().is_some() }

/// 📋️ Owns one bounded helper and its exact response until its funded close.
#[derive(Default)]
pub struct WindowsClipboardReadPort { child: Option<ChildPipe>, tag: Option<u8>, end: bool, kill_sent: bool }

impl WindowsClipboardReadPort {
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { copy_bytes: if self.child.is_some() { std::mem::size_of::<Self>() } else { 0 }, depth: 1, ..Default::default() })
    }
    fn failure(message: &'static str) -> OriginalTurnFailure { ValueError::literal(ValueRefusalKind::UnsupportedOwner, message).into() }
}

impl BoundedClipboardReadPort for WindowsClipboardReadPort {
    fn read(&mut self, destination: &mut [u8], cx: &mut StepContext<'_>) -> Result<ClipboardReadProgress, OriginalTurnFailure> {
        use ClipboardReadProgress::{Absent, Data, End, Pending};
        if cx.should_yield() || cx.is_cancelled() { return Ok(Pending); }
        let grant = cx.retained_grant();
        let metadata = std::mem::size_of::<Self>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < metadata { return Ok(Pending); }
        if self.child.is_none() {
            let helper = HELPER.get().ok_or_else(|| Self::failure("Windows clipboard helper was not registered"))?;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
            cx.consume_fuel(1);
            self.child = Some(ChildPipe::spawn(helper).map_err(|_| Self::failure("Windows clipboard helper could not be isolated"))?);
            return Ok(Pending);
        }
        let child = self.child.as_mut().expect("admitted clipboard child");
        if self.end {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
            cx.consume_fuel(1);
            return match child.poll_exit().map_err(|_| Self::failure("clipboard helper status unavailable"))? {
                None => Ok(Pending),
                Some(true) if self.tag == Some(TEXT) => Ok(End),
                Some(true) if self.tag == Some(ABSENT) => Ok(Absent),
                Some(_) => Err(Self::failure("clipboard helper refused its response")),
            };
        }
        let available = destination.len().min(grant.maximum_copy_bytes.saturating_sub(metadata));
        if available == 0 { return Ok(Pending); }
        let mut status = [0u8];
        let target = if self.tag == Some(TEXT) { &mut destination[..available] } else { &mut status[..] };
        let Some(count) = child.read(target).map_err(|_| Self::failure("clipboard helper pipe failed"))? else { return Ok(Pending) };
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata + count, ..Default::default() })?;
        cx.consume_fuel(1);
        if count == 0 { self.end = true; return Ok(Pending); }
        match self.tag {
            Some(TEXT) => Ok(Data(count)),
            None if matches!(status[0], TEXT | ABSENT) => { self.tag = Some(status[0]); Ok(Pending) }
            _ => Err(Self::failure("clipboard helper emitted an invalid header")),
        }
    }

    fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(child) = self.child.as_mut() else { return Ok(true) };
        let grant = cx.retained_grant();
        let metadata = std::mem::size_of::<Self>();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < metadata { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
        cx.consume_fuel(1);
        if child.poll_exit().map_err(|_| Self::failure("clipboard helper could not be collected"))?.is_some() {
            self.child = None;
            return Ok(true);
        }
        if !self.kill_sent { child.kill().map_err(|_| Self::failure("clipboard helper could not be cancelled"))?; self.kill_sent = true; }
        Ok(false)
    }
}
