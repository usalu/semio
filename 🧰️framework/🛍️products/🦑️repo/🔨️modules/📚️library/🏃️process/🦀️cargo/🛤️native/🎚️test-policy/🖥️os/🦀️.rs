//! 🖥️ The two operating system facts a budgeted test step needs: its own interrupt (a budget expired) and the capture of standard output (the nextest binary metadata) around a child that inherits it.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

#[cfg(unix)]
mod platform {
    use super::*;
    use std::os::fd::AsRawFd;

    unsafe extern "C" {
        fn dup(descriptor: i32) -> i32;
        fn dup2(source: i32, target: i32) -> i32;
        fn close(descriptor: i32) -> i32;
        fn kill(process: i32, signal: i32) -> i32;
        fn getpid() -> i32;
    }

    pub fn interrupt_self() { unsafe { kill(getpid(), 2); } }

    pub fn redirect_stdout<T>(path: &Path, body: impl FnOnce() -> T) -> io::Result<T> {
        let file = File::create(path)?;
        io::stdout().flush()?;
        let saved = unsafe { dup(1) };
        if saved < 0 { return Err(io::Error::last_os_error()); }
        if unsafe { dup2(file.as_raw_fd(), 1) } < 0 { let error = io::Error::last_os_error(); unsafe { close(saved); } return Err(error); }
        let result = body();
        let _ = io::stdout().flush();
        unsafe { dup2(saved, 1); close(saved); }
        Ok(result)
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    const STANDARD_OUTPUT: u32 = 0xFFFF_FFF5;

    unsafe extern "system" {
        fn GetStdHandle(identifier: u32) -> *mut c_void;
        fn SetStdHandle(identifier: u32, handle: *mut c_void) -> i32;
        fn GenerateConsoleCtrlEvent(event: u32, group: u32) -> i32;
    }

    pub fn interrupt_self() { unsafe { GenerateConsoleCtrlEvent(0, 0); } }

    pub fn redirect_stdout<T>(path: &Path, body: impl FnOnce() -> T) -> io::Result<T> {
        let file = File::create(path)?;
        io::stdout().flush()?;
        let saved = unsafe { GetStdHandle(STANDARD_OUTPUT) };
        if unsafe { SetStdHandle(STANDARD_OUTPUT, file.as_raw_handle()) } == 0 { return Err(io::Error::last_os_error()); }
        let result = body();
        let _ = io::stdout().flush();
        unsafe { SetStdHandle(STANDARD_OUTPUT, saved); }
        Ok(result)
    }
}

/// 🛑 Delivers the console interrupt of this process to itself, which stops the owned child tree the way a terminal interrupt does.
pub fn interrupt_self() { platform::interrupt_self() }

/// 📸 Runs `body` with the standard output of this process, and of every child that inherits it, written to the file at `path`.
pub fn redirect_stdout<T>(path: &Path, body: impl FnOnce() -> T) -> io::Result<T> { platform::redirect_stdout(path, body) }
