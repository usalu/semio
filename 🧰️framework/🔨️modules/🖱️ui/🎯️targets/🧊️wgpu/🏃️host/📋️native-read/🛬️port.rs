use std::ffi::CString;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::sync::OnceLock;

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};

use super::{ABSENT, NATIVE_CLIPBOARD_READ_FLAG, TEXT};
use super::super::{BoundedClipboardReadPort, ClipboardReadProgress};

#[path = "🚰️pipe.rs"]
mod pipe;
use pipe::ChildPipe;

static HELPER: OnceLock<CString> = OnceLock::new();

/// 🧭 Registers the early native renderer entrypoint as the trusted clipboard process executable.
pub fn configure_native_clipboard_helper() -> io::Result<()> {
    let path = std::env::current_exe()?;
    let path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::other("native clipboard helper path contains an embedded NUL"))?;
    let _ = HELPER.set(path);
    Ok(())
}

pub fn clipboard_helper_available() -> bool {
    HELPER.get().is_some()
}

/// 📋 Retains the exact child and its text mode through the original worker's read and close turns.
#[derive(Default)]
pub struct MacClipboardReadPort {
    child: Option<ChildPipe>,
    tag: Option<u8>,
    end_of_pipe: bool,
    kill_sent: bool,
}

impl MacClipboardReadPort {
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand {
            copy_bytes: if self.child.is_some() { std::mem::size_of::<Self>() } else { 0 },
            depth: 1,
            ..Default::default()
        })
    }

    fn failure(message: &'static str) -> OriginalTurnFailure {
        ValueError::literal(ValueRefusalKind::UnsupportedOwner, message).into()
    }
}

impl BoundedClipboardReadPort for MacClipboardReadPort {
    fn read(&mut self, destination: &mut [u8], cx: &mut StepContext<'_>) -> Result<ClipboardReadProgress, OriginalTurnFailure> {
        use ClipboardReadProgress::{Absent, Data, End, Pending};
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(Pending);
        }
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(Pending);
        }
        let metadata = std::mem::size_of::<Self>();
        if self.child.is_none() {
            if grant.maximum_copy_bytes < metadata {
                return Ok(Pending);
            }
            let helper = HELPER.get().ok_or_else(|| Self::failure("native clipboard helper was not registered"))?;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
            cx.consume_fuel(1);
            self.child = Some(ChildPipe::spawn(helper, NATIVE_CLIPBOARD_READ_FLAG).map_err(|_| Self::failure("native clipboard helper failed to start"))?);
            return Ok(Pending);
        }
        let child = self.child.as_mut().expect("native clipboard process was admitted");
        if self.end_of_pipe {
            if grant.maximum_copy_bytes < metadata {
                return Ok(Pending);
            }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
            cx.consume_fuel(1);
            return match child.poll_exit().map_err(|_| Self::failure("native clipboard helper status unavailable"))? {
                None => Ok(Pending),
                Some(true) if self.tag == Some(TEXT) => Ok(End),
                Some(true) if self.tag == Some(ABSENT) => Ok(Absent),
                Some(_) => Err(Self::failure("native clipboard helper refused its text response")),
            };
        }
        let available = destination.len().min(grant.maximum_copy_bytes.saturating_sub(metadata));
        if available == 0 {
            return Ok(Pending);
        }
        let mut status = [0];
        let count = match child.read(if self.tag == Some(TEXT) { &mut destination[..available] } else { &mut status }) {
            Ok(count) => count,
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => return Ok(Pending),
            Err(_) => return Err(Self::failure("native clipboard helper pipe failed")),
        };
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count + metadata, ..Default::default() })?;
        cx.consume_fuel(1);
        if count == 0 {
            self.end_of_pipe = true;
            return Ok(Pending);
        }
        match self.tag {
            Some(TEXT) => Ok(Data(count)),
            None if matches!(status[0], TEXT | ABSENT) => {
                self.tag = Some(status[0]);
                Ok(Pending)
            }
            _ => Err(Self::failure("native clipboard helper emitted an invalid header")),
        }
    }

    fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(child) = self.child.as_mut() else { return Ok(true) };
        let grant = cx.retained_grant();
        let metadata = std::mem::size_of::<Self>();
        if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < metadata {
            return Ok(false);
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() })?;
        cx.consume_fuel(1);
        if child.poll_exit().map_err(|_| Self::failure("native clipboard helper could not be collected"))?.is_some() {
            self.child = None;
            return Ok(true);
        }
        if !self.kill_sent {
            child.request_kill().map_err(|_| Self::failure("native clipboard helper could not be cancelled"))?;
            self.kill_sent = true;
        }
        Ok(false)
    }
}
