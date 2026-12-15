//! 🪟️ Shares Windows child lifetime and console handling across repository entry points.
#[path = "🔌️abi/🦀️.rs"]
mod job;

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::{CommandExt, ProcThreadAttributeList};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetConsoleWindow() -> *mut std::ffi::c_void;
    fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
}

/// 🪢️ Owns a job that terminates the child when the last job handle closes.
pub struct ChildJob(OwnedHandle);

impl ChildJob {
    /// 🔒️ Enrolls a child in a Job Object before any of its code runs.
    ///
    /// [Win32 process attributes](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute)
    pub fn spawn(command: &mut Command, detached_children: bool) -> io::Result<(Child, Self)> {
        const PROC_THREAD_ATTRIBUTE_JOB_LIST: usize = 0x0002_000d;
        unsafe {
            let raw = job::CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if raw.is_null() { return Err(io::Error::last_os_error()); }
            let handle = OwnedHandle::from_raw_handle(raw);
            let mut limits: job::Extended = std::mem::zeroed();
            limits.basic.flags = job::LIMIT_KILL_ON_JOB_CLOSE;
            if detached_children { limits.basic.flags |= job::LIMIT_SILENT_BREAKAWAY_OK; }
            if job::SetInformationJobObject(raw, job::EXTENDED_LIMIT_INFORMATION,
                (&mut limits as *mut job::Extended).cast(), std::mem::size_of_val(&limits) as u32) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let handles = [raw];
            let attributes = ProcThreadAttributeList::build().attribute(PROC_THREAD_ATTRIBUTE_JOB_LIST, &handles).finish()?;
            let child = command.spawn_with_attributes(&attributes)?;
            Ok((child, Self(handle)))
        }
    }

    /// 🔢️ Counts the enrolled processes whose physical lifetime is still active.
    pub fn active_processes(&self) -> io::Result<u32> {
        let mut info = job::Accounting { times: [0; 4], page_faults: 0, total_processes: 0, active_processes: 0, terminated_processes: 0 };
        let success = unsafe { job::QueryInformationJobObject(self.0.as_raw_handle(), job::BASIC_ACCOUNTING_INFORMATION,
            (&mut info as *mut job::Accounting).cast(), std::mem::size_of_val(&info) as u32, std::ptr::null_mut()) };
        if success != 0 { Ok(info.active_processes) } else { Err(io::Error::last_os_error()) }
    }

    /// 🛑️ Terminates the job and its enrolled processes.
    pub fn terminate(&self, code: u32) -> io::Result<()> {
        if unsafe { job::TerminateJobObject(self.0.as_raw_handle(), code) } != 0 { Ok(()) }
        else { Err(io::Error::last_os_error()) }
    }
}

/// 🫥️ Preserves an existing console without creating a window for a windowless parent.
pub fn configure_console(command: &mut Command) {
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let console = if unsafe { GetConsoleWindow() }.is_null() { CREATE_NO_WINDOW } else { 0 };
    command.creation_flags(BELOW_NORMAL_PRIORITY_CLASS | console);
}

/// 🚦 Preserves the command status and maps a console interrupt to its shell exit code.
pub fn exit_code(status: std::process::ExitStatus) -> i32 {
    match status.code() {
        Some(code) if code as u32 == 0xc000013a => 130,
        Some(code) => code,
        None => 1,
    }
}

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn intercept_console_interrupt(event: u32) -> i32 {
    if !matches!(event, 0 | 1) { return 0; }
    INTERRUPTED.store(true, Ordering::Relaxed);
    1
}

/// 🎚️ Lets an inherited console deliver Ctrl+C to the runtime while the launcher waits for its exit.
pub struct ConsoleInterruptGuard(bool);

impl ConsoleInterruptGuard {
    /// 🔔️ Adds a scoped handler when the launcher shares a console.
    pub fn new() -> Option<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        if unsafe { GetConsoleWindow() }.is_null() { return Some(Self(false)); }
        (unsafe { SetConsoleCtrlHandler(Some(intercept_console_interrupt), 1) } != 0).then_some(Self(true))
    }

    /// 🛑️ Reports cancellation while the parent is preparing a launch.
    pub fn interrupted(&self) -> bool { INTERRUPTED.load(Ordering::Relaxed) }
}

impl Drop for ConsoleInterruptGuard {
    fn drop(&mut self) {
        if self.0 { unsafe { SetConsoleCtrlHandler(Some(intercept_console_interrupt), 0); } }
    }
}
