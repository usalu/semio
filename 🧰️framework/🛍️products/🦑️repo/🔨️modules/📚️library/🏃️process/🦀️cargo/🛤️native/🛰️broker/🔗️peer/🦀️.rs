//! 🔗 Process provenance sampled from a locally accepted broker connection.

use semio_framework_process_identity::{OwnerObservation, ProcessTreeRelation, process_tree_relation};

/// 🪪 Kernel peer PID paired with a stable local process observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerProcess {
    process: OwnerObservation,
}

impl PeerProcess {
    /// 🔎 The boot, process birth and observation clocks sampled for the connected PID.
    pub fn process(self) -> OwnerObservation {
        self.process
    }

    /// 🌿 Checks strict lineage against a separately issued live attempt identity.
    pub fn inside(self, attempt: OwnerObservation) -> bool {
        process_tree_relation(self.process, attempt) == Some(ProcessTreeRelation::Inside)
    }
}

#[cfg(unix)]
pub(super) fn observe_unix(stream: &std::os::unix::net::UnixStream) -> Option<PeerProcess> {
    let process = semio_framework_process_identity::socket_peer::observe_unix_peer(stream)?;
    Some(PeerProcess { process })
}

#[cfg(unix)]
pub(super) fn abort_unix(stream: &std::os::unix::net::UnixStream) {
    let _ = stream.shutdown(std::net::Shutdown::Both);
}

#[cfg(windows)]
pub(super) fn abort_local_pipe(file: &std::fs::File) {
    use std::{ffi::c_void, os::windows::io::AsRawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn DisconnectNamedPipe(pipe: *mut c_void) -> i32;
    }
    unsafe { DisconnectNamedPipe(file.as_raw_handle()) };
}

#[cfg(windows)]
pub(super) const LOCAL_PIPE_MODE: u32 = 0x00000008;

#[cfg(windows)]
pub(super) fn observe_local_pipe(file: &std::fs::File) -> Option<PeerProcess> {
    use std::{ffi::c_void, os::windows::io::AsRawHandle};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetNamedPipeClientProcessId(pipe: *mut c_void, client_pid: *mut u32) -> i32;
    }
    let process = semio_framework_process_identity::socket_peer::observe_peer_process(|| {
        let mut pid = 0;
        let result = unsafe { GetNamedPipeClientProcessId(file.as_raw_handle(), &mut pid) };
        (result != 0).then_some(pid)
    })?;
    Some(PeerProcess { process })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
