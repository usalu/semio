//! 🖥️ The operating system facts a budgeted test step needs: its own interrupt (a budget expired), the capture of standard output (the nextest binary metadata) and its tee (every line passes through at once while a counter reads it) around a child that inherits it.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::mem::ManuallyDrop;
use std::path::Path;

/// 🚰 Forwards every line to `echo` the moment it arrives and shows it to `on_line`; ends when the pipe closes.
fn pump(mut reader: impl BufRead, echo: &mut impl Write, on_line: &mut dyn FnMut(&str)) {
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => { let _ = echo.write_all(&line); let _ = echo.flush(); on_line(&String::from_utf8_lossy(&line)); }
        }
    }
}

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

    pub fn tee_stdout<T>(body: impl FnOnce() -> T, on_line: &mut (dyn FnMut(&str) + Send)) -> io::Result<T> {
        use std::os::fd::FromRawFd;
        let (reader, writer) = io::pipe()?;
        io::stdout().flush()?;
        let saved = unsafe { dup(1) };
        if saved < 0 { return Err(io::Error::last_os_error()); }
        if unsafe { dup2(writer.as_raw_fd(), 1) } < 0 { let error = io::Error::last_os_error(); unsafe { close(saved); } return Err(error); }
        let result = std::thread::scope(|scope| {
            let forwarder = scope.spawn(move || {
                let mut echo = ManuallyDrop::new(unsafe { File::from_raw_fd(saved) });
                pump(BufReader::new(reader), &mut *echo, on_line);
            });
            let result = body();
            let _ = io::stdout().flush();
            unsafe { dup2(saved, 1); }
            drop(writer);
            let _ = forwarder.join();
            result
        });
        unsafe { close(saved); }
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

    pub fn tee_stdout<T>(body: impl FnOnce() -> T, on_line: &mut (dyn FnMut(&str) + Send)) -> io::Result<T> {
        use std::os::windows::io::{FromRawHandle, RawHandle};
        let (reader, writer) = io::pipe()?;
        io::stdout().flush()?;
        let saved = unsafe { GetStdHandle(STANDARD_OUTPUT) };
        if unsafe { SetStdHandle(STANDARD_OUTPUT, writer.as_raw_handle()) } == 0 { return Err(io::Error::last_os_error()); }
        let result = std::thread::scope(|scope| {
            let forwarder = scope.spawn(move || {
                let mut echo = ManuallyDrop::new(unsafe { File::from_raw_handle(saved as RawHandle) });
                pump(BufReader::new(reader), &mut *echo, on_line);
            });
            let result = body();
            let _ = io::stdout().flush();
            unsafe { SetStdHandle(STANDARD_OUTPUT, saved); }
            drop(writer);
            let _ = forwarder.join();
            result
        });
        Ok(result)
    }
}

/// 🛑 Delivers the console interrupt of this process to itself, which stops the owned child tree the way a terminal interrupt does.
pub fn interrupt_self() { platform::interrupt_self() }

/// 📸 Runs `body` with the standard output of this process, and of every child that inherits it, written to the file at `path`.
pub fn redirect_stdout<T>(path: &Path, body: impl FnOnce() -> T) -> io::Result<T> { platform::redirect_stdout(path, body) }

/// 🚰 Runs `body` with the standard output of this process, and of every child that inherits it, forwarded line by line to the original output at once while `on_line` reads each line.
pub fn tee_stdout<T>(body: impl FnOnce() -> T, on_line: &mut (dyn FnMut(&str) + Send)) -> io::Result<T> { platform::tee_stdout(body, on_line) }

#[cfg(test)]
#[test]
fn the_pump_forwards_every_line_unchanged_while_it_counts_the_results() {
    let input = b"running 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\nlast line without newline";
    let (mut echo, mut seen) = (Vec::new(), Vec::new());
    pump(BufReader::new(&input[..]), &mut echo, &mut |line| seen.push(line.to_owned()));
    assert_eq!(echo, input);
    assert_eq!(seen.len(), 3);
    assert!(seen[1].starts_with("test result: "));
}
