//! 🔗 Observes the process attached to a local transport.

use super::{OwnerObservation, observe};

/// 🪪 Rechecks a PID and the corresponding current birth, using the caller's kernel peer lookup.
pub fn observe_peer_process(kernel_pid: impl FnMut() -> Option<u32>) -> Option<OwnerObservation> {
    capture(kernel_pid, observe)
}

fn capture(mut kernel_pid: impl FnMut() -> Option<u32>, mut sample: impl FnMut(u64) -> Option<OwnerObservation>) -> Option<OwnerObservation> {
    let pid = u64::from(kernel_pid()?);
    if pid == 0 {
        return None;
    }
    let first = sample(pid)?;
    if u64::from(kernel_pid()?) != pid {
        return None;
    }
    let second = sample(pid)?;
    (first.pid == pid && second.pid == pid && first.start_ms == second.start_ms && first.boot_at_ms == second.boot_at_ms).then_some(second)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod socket {
    use std::ffi::c_void;
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;

    unsafe extern "C" {
        fn getsockopt(fd: i32, level: i32, option: i32, value: *mut c_void, length: *mut u32) -> i32;
    }

    fn option(stream: &UnixStream, level: i32, name: i32, words: &mut [i32]) -> bool {
        let expected = size_of_val(words) as u32;
        let mut length = expected;
        let result = unsafe { getsockopt(stream.as_raw_fd(), level, name, words.as_mut_ptr().cast(), &mut length) };
        result == 0 && length == expected
    }

    #[cfg(target_os = "linux")]
    pub(super) fn pid(stream: &UnixStream) -> Option<u32> {
        const SOL_SOCKET: i32 = 1;
        const SO_PEERCRED: i32 = 17;
        let mut credentials = [0_i32; 3];
        option(stream, SOL_SOCKET, SO_PEERCRED, &mut credentials).then_some(())?;
        u32::try_from(credentials[0]).ok()
    }

    #[cfg(target_os = "macos")]
    pub(super) fn pid(stream: &UnixStream) -> Option<u32> {
        const SOL_LOCAL: i32 = 0;
        const LOCAL_PEERPID: i32 = 2;
        let mut peer = 0_i32;
        option(stream, SOL_LOCAL, LOCAL_PEERPID, std::slice::from_mut(&mut peer)).then_some(())?;
        u32::try_from(peer).ok()
    }
}

/// 🧷 Samples the kernel's recorded peer PID on this connected Unix stream and its current birth.
#[cfg(unix)]
pub fn observe_unix_peer(stream: &std::os::unix::net::UnixStream) -> Option<OwnerObservation> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return observe_peer_process(|| socket::pid(stream));
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = stream;
        None
    }
}

/// 🧭 Checks the recorded socket peer against the independently measured birth from before connect.
/// The caller keeps this same connection for the request and rechecks the expected process after it.
#[cfg(unix)]
pub fn verify_unix_peer(stream: &std::os::unix::net::UnixStream, expected: OwnerObservation) -> Option<OwnerObservation> {
    let peer = observe_unix_peer(stream)?;
    (peer.pid == expected.pid && peer.start_ms == expected.start_ms && peer.boot_at_ms == expected.boot_at_ms).then_some(peer)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
