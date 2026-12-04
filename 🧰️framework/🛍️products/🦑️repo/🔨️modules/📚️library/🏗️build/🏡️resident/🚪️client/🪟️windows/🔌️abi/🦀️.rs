//! 🔌️ Native named-pipe, token and completion calls used by the resident client.
use std::ffi::c_void;
use std::os::windows::io::RawHandle;

#[repr(C)]
pub(super) struct Overlapped {
    pub internal: usize,
    pub internal_high: usize,
    pub offset: [u32; 2],
    pub event: RawHandle,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub(super) fn GetNamedPipeServerProcessId(pipe: RawHandle, process: *mut u32) -> i32;
    pub(super) fn WaitNamedPipeW(pipe: *const u16, milliseconds: u32) -> i32;
    pub(super) fn GetCurrentProcess() -> RawHandle;
    pub(super) fn OpenProcess(access: u32, inherit: i32, process: u32) -> RawHandle;
    pub(super) fn CreateEventW(attributes: *const c_void, manual_reset: i32, signalled: i32, name: *const u16) -> RawHandle;
    pub(super) fn ResetEvent(event: RawHandle) -> i32;
    pub(super) fn WaitForSingleObject(handle: RawHandle, milliseconds: u32) -> u32;
    pub(super) fn ReadFile(handle: RawHandle, data: *mut c_void, length: u32, count: *mut u32, overlap: *mut Overlapped) -> i32;
    pub(super) fn WriteFile(handle: RawHandle, data: *const c_void, length: u32, count: *mut u32, overlap: *mut Overlapped) -> i32;
    pub(super) fn GetOverlappedResult(handle: RawHandle, overlap: *mut Overlapped, count: *mut u32, wait: i32) -> i32;
    pub(super) fn CancelIoEx(handle: RawHandle, overlap: *mut Overlapped) -> i32;
    pub(super) fn SetConsoleCtrlHandler(handler: Option<unsafe extern "system" fn(u32) -> i32>, add: i32) -> i32;
}

#[repr(C)]
pub(super) struct TokenUser {
    pub sid: *const c_void,
    pub attributes: u32,
}

#[link(name = "advapi32")]
unsafe extern "system" {
    pub(super) fn OpenProcessToken(process: RawHandle, access: u32, token: *mut RawHandle) -> i32;
    pub(super) fn GetTokenInformation(token: RawHandle, class: u32, buffer: *mut c_void, length: u32, needed: *mut u32) -> i32;
    pub(super) fn EqualSid(left: *const c_void, right: *const c_void) -> i32;
}

#[link(name = "bcrypt")]
unsafe extern "system" {
    pub(super) fn BCryptGenRandom(algorithm: RawHandle, buffer: *mut u8, length: u32, flags: u32) -> i32;
}
