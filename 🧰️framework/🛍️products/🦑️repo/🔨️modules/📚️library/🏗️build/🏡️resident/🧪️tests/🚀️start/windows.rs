//! 🪟️ Exercises two real current-account pipe connections without starting a service.

use super::*;
use std::ffi::c_void;
use std::fs::File;
use std::os::windows::io::{AsRawHandle, FromRawHandle, RawHandle};
use std::ptr::{null, null_mut};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(name: *const u16, open_mode: u32, pipe_mode: u32, instances: u32, output_size: u32, input_size: u32,
        timeout: u32, attributes: *const c_void) -> RawHandle;
    fn ConnectNamedPipe(pipe: RawHandle, overlap: *mut c_void) -> i32;
    fn FlushFileBuffers(file: RawHandle) -> i32;
}

fn instance(name: &[u16]) -> File {
    let raw = unsafe { CreateNamedPipeW(name.as_ptr(), 3, 8, 2, 4096, 4096, 250, null()) };
    assert_ne!(raw as isize, -1, "{}", io::Error::last_os_error());
    unsafe { File::from_raw_handle(raw) }
}

fn accept(pipe: &File) {
    if unsafe { ConnectNamedPipe(pipe.as_raw_handle(), null_mut()) } == 0 {
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(535));
    }
}

#[test]
fn two_current_account_pipes_confirm_only_while_the_first_is_connected() {
    let interrupt = Interrupt::listen().unwrap();
    for close_first in [false, true] {
        let endpoint = format!(r"\\.\pipe\semio-resident-warm-test-{}-{close_first}", std::process::id());
        let name: Vec<_> = endpoint.encode_utf16().chain([0]).collect();
        let first = instance(&name);
        let (done, hold) = std::sync::mpsc::channel();
        let server = std::thread::spawn(move || {
            accept(&first);
            let mut second = instance(&name);
            accept(&second);
            let first = (!close_first).then_some(first);
            answer(&mut second, "{\"t\":\"service-status\",\"id\":1}\n");
            unsafe { FlushFileBuffers(second.as_raw_handle()); }
            if first.is_some() { hold.recv_timeout(Duration::from_secs(2)).unwrap(); }
        });
        let result = observe(Path::new(&endpoint), IMPLEMENTATION, Duration::from_secs(2), &interrupt, |row| (row["id"] == 1).then_some(()));
        done.send(()).ok();
        server.join().unwrap();
        if close_first { assert!(result.ok().flatten().is_none()); }
        else { assert_eq!(result.unwrap(), Some(())); }
    }
}
