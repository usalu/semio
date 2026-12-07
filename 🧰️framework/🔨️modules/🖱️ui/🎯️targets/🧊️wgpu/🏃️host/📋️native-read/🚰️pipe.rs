use std::ffi::{CStr, c_char, c_int, c_void};
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::ptr;

const F_GETFL: c_int = 3;
const F_SETFL: c_int = 4;
const F_SETFD: c_int = 2;
const F_DUPFD_CLOEXEC: c_int = 67;
const FD_CLOEXEC: c_int = 1;
const O_NONBLOCK: c_int = 4;
const WNOHANG: c_int = 1;
const SIGKILL: c_int = 9;
const ESRCH: c_int = 3;
const POSIX_SPAWN_CLOEXEC_DEFAULT: i16 = 0x4000;

type SpawnActions = *mut c_void;
type SpawnAttributes = *mut c_void;

unsafe extern "C" {
    fn pipe(fds: *mut c_int) -> c_int;
    fn fcntl(fd: c_int, command: c_int, ...) -> c_int;
    fn kill(pid: c_int, signal: c_int) -> c_int;
    fn waitpid(pid: c_int, status: *mut c_int, flags: c_int) -> c_int;
    fn posix_spawn(pid: *mut c_int, executable: *const c_char, actions: *const SpawnActions, attributes: *const SpawnAttributes, arguments: *const *const c_char, environment: *const *const c_char) -> c_int;
    fn posix_spawnattr_init(attributes: *mut SpawnAttributes) -> c_int;
    fn posix_spawnattr_destroy(attributes: *mut SpawnAttributes) -> c_int;
    fn posix_spawnattr_setflags(attributes: *mut SpawnAttributes, flags: i16) -> c_int;
    fn posix_spawn_file_actions_init(actions: *mut SpawnActions) -> c_int;
    fn posix_spawn_file_actions_destroy(actions: *mut SpawnActions) -> c_int;
    fn posix_spawn_file_actions_adddup2(actions: *mut SpawnActions, fd: c_int, new_fd: c_int) -> c_int;
    fn posix_spawn_file_actions_addopen(actions: *mut SpawnActions, fd: c_int, path: *const c_char, flags: c_int, mode: u16) -> c_int;
}

fn posix_result(status: c_int) -> io::Result<()> {
    if status == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(status)) }
}

struct Actions(SpawnActions);

impl Actions {
    fn new() -> io::Result<Self> {
        let mut actions = ptr::null_mut();
        posix_result(unsafe { posix_spawn_file_actions_init(&mut actions) })?;
        Ok(Self(actions))
    }
}

impl Drop for Actions {
    fn drop(&mut self) {
        unsafe { posix_spawn_file_actions_destroy(&mut self.0) };
    }
}

struct Attributes(SpawnAttributes);

impl Attributes {
    fn new() -> io::Result<Self> {
        let mut attributes = ptr::null_mut();
        posix_result(unsafe { posix_spawnattr_init(&mut attributes) })?;
        let mut owner = Self(attributes);
        posix_result(unsafe { posix_spawnattr_setflags(&mut owner.0, POSIX_SPAWN_CLOEXEC_DEFAULT) })?;
        Ok(owner)
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { posix_spawnattr_destroy(&mut self.0) };
    }
}

fn private_fd(fd: OwnedFd) -> io::Result<OwnedFd> {
    let raw = fd.as_raw_fd();
    if unsafe { fcntl(raw, F_SETFD, FD_CLOEXEC) } < 0 {
        return Err(io::Error::last_os_error());
    }
    if raw > 2 {
        return Ok(fd);
    }
    let copy = unsafe { fcntl(raw, F_DUPFD_CLOEXEC, 3) };
    if copy < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { OwnedFd::from_raw_fd(copy) })
}

/// 🚰 Owns a child PID and a nonblocking, close-on-exec read descriptor.
pub(super) struct ChildPipe {
    pid: Option<c_int>,
    output: File,
    succeeded: bool,
}

impl ChildPipe {
    pub(super) fn spawn(path: &CStr, argument: &CStr) -> io::Result<Self> {
        let mut endpoints = [0; 2];
        if unsafe { pipe(endpoints.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let read = unsafe { OwnedFd::from_raw_fd(endpoints[0]) };
        let write = unsafe { OwnedFd::from_raw_fd(endpoints[1]) };
        let read = private_fd(read)?;
        let write = private_fd(write)?;
        let read_fd = read.as_raw_fd();
        let flags = unsafe { fcntl(read_fd, F_GETFL) };
        if flags < 0 || unsafe { fcntl(read_fd, F_SETFL, flags | O_NONBLOCK) } < 0 {
            return Err(io::Error::last_os_error());
        }
        let mut actions = Actions::new()?;
        posix_result(unsafe { posix_spawn_file_actions_addopen(&mut actions.0, 0, c"/dev/null".as_ptr(), 0, 0) })?;
        posix_result(unsafe { posix_spawn_file_actions_adddup2(&mut actions.0, write.as_raw_fd(), 1) })?;
        posix_result(unsafe { posix_spawn_file_actions_addopen(&mut actions.0, 2, c"/dev/null".as_ptr(), 1, 0) })?;
        let arguments = [path.as_ptr(), argument.as_ptr(), ptr::null()];
        let environment = [ptr::null()];
        let attributes = Attributes::new()?;
        let mut pid = 0;
        posix_result(unsafe { posix_spawn(&mut pid, path.as_ptr(), &actions.0, &attributes.0, arguments.as_ptr(), environment.as_ptr()) })?;
        Ok(Self { pid: Some(pid), output: File::from(read), succeeded: false })
    }

    pub(super) fn read(&mut self, destination: &mut [u8]) -> io::Result<usize> {
        self.output.read(destination)
    }

    pub(super) fn poll_exit(&mut self) -> io::Result<Option<bool>> {
        let Some(pid) = self.pid else { return Ok(Some(self.succeeded)) };
        let mut status = 0;
        let result = unsafe { waitpid(pid, &mut status, WNOHANG) };
        if result == pid {
            self.pid = None;
            self.succeeded = status == 0;
            return Ok(Some(self.succeeded));
        }
        if result == 0 { return Ok(None); }
        let error = io::Error::last_os_error();
        if error.kind() == io::ErrorKind::Interrupted { return Ok(None); }
        Err(error)
    }

    pub(super) fn request_kill(&self) -> io::Result<()> {
        let Some(pid) = self.pid else { return Ok(()) };
        if unsafe { kill(pid, SIGKILL) } == 0 { return Ok(()); }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(ESRCH) { return Ok(()); }
        Err(error)
    }
}

impl Drop for ChildPipe {
    fn drop(&mut self) {
        if let Some(pid) = self.pid {
            let _ = self.request_kill();
            let mut status = 0;
            while unsafe { waitpid(pid, &mut status, 0) } < 0
                && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn child_pipe_preserves_exact_small_reads_and_exit() {
        let mut child = ChildPipe::spawn(c"/usr/bin/printf", c"1é🧩\n").unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut received = Vec::new();
        loop {
            let mut chunk = [0; 2];
            match child.read(&mut chunk) {
                Ok(0) => break,
                Ok(count) => received.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => std::thread::yield_now(),
                Err(error) => panic!("test child pipe failed: {error}"),
            }
            assert!(Instant::now() < deadline);
        }
        while child.poll_exit().unwrap().is_none() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(child.poll_exit().unwrap(), Some(true));
        assert_eq!(received, "1é🧩\n".as_bytes());
    }

    #[test]
    fn child_pipe_kills_and_reaps_only_its_owned_process() {
        let mut child = ChildPipe::spawn(c"/bin/sleep", c"60").unwrap();
        child.request_kill().unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while child.poll_exit().unwrap().is_none() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(child.poll_exit().unwrap(), Some(false));
    }
}
