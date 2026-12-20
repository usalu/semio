//! 🪟️ Connects the resident client to a named pipe served by the current Windows account.
#[path = "🔌️abi/🦀️.rs"]
mod win;

use std::fs::{File, OpenOptions};
use std::io::{self, BufReader, Read};
use std::os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle}};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::status::{self, StatusReply};

const WAIT_OBJECT: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const ERROR_PIPE_BUSY: i32 = 231;
const ERROR_IO_PENDING: i32 = 997;

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn interrupt(event: u32) -> i32 {
    if !matches!(event, 0 | 1) { return 0; }
    INTERRUPTED.store(true, Ordering::Relaxed);
    1
}

pub(super) struct Interrupt;

impl Interrupt {
    pub(super) fn listen() -> io::Result<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        if unsafe { win::SetConsoleCtrlHandler(Some(interrupt), 1) } != 0 { Ok(Self) }
        else { Err(io::Error::last_os_error()) }
    }

    pub(super) fn received(&self) -> bool { INTERRUPTED.load(Ordering::Relaxed) }

    pub(super) fn finish(self) -> bool {
        drop(self);
        INTERRUPTED.load(Ordering::Relaxed)
    }
}

impl Drop for Interrupt {
    fn drop(&mut self) { unsafe { win::SetConsoleCtrlHandler(Some(interrupt), 0); } }
}

fn last_handle(value: RawHandle) -> io::Result<OwnedHandle> {
    if value.is_null() { Err(io::Error::last_os_error()) }
    else { Ok(unsafe { OwnedHandle::from_raw_handle(value) }) }
}

fn dial_until(endpoint: &Path, deadline: Instant, interrupt: &Interrupt) -> io::Result<File> {
    const FILE_FLAG_OVERLAPPED: u32 = 0x4000_0000;
    const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;
    let mut pipe_name: Vec<u16> = endpoint.as_os_str().encode_wide().collect();
    pipe_name.push(0);
    loop {
        match OpenOptions::new().read(true).write(true).share_mode(0)
            .security_qos_flags(SECURITY_IDENTIFICATION).custom_flags(FILE_FLAG_OVERLAPPED).open(endpoint) {
            Ok(pipe) => return Ok(pipe),
            Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                let interval = status::remaining(deadline, interrupt)?.as_millis().clamp(1, 50);
                if unsafe { win::WaitNamedPipeW(pipe_name.as_ptr(), interval as u32) } == 0 {
                    let error = io::Error::last_os_error();
                    if error.raw_os_error() != Some(121) { return Err(error); }
                }
            }
            Err(error) => return Err(error),
        }
    }
}

pub(super) fn open_held(endpoint: &Path, deadline: Instant, interrupt: &Interrupt) -> io::Result<File> {
    status::remaining(deadline, interrupt)?;
    let pipe = dial_until(endpoint, deadline, interrupt)?;
    if !same_account(&pipe)? { return Err(io::Error::from(io::ErrorKind::PermissionDenied)); }
    Ok(pipe)
}

pub(super) fn still_held(pipe: &mut File) -> io::Result<bool> {
    let mut available = 0;
    let ok = unsafe { win::PeekNamedPipe(pipe.as_raw_handle(), null_mut(), 0, null_mut(), &mut available, null_mut()) };
    if ok == 0 { return Err(io::Error::last_os_error()); }
    Ok(available == 0 && same_account(pipe)?)
}

pub(super) fn host_status(endpoint: &Path, wire: &[u8], deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<Option<serde_json::Value>> {
    let pipe = open_held(endpoint, deadline, interrupt)?;
    let event = || last_handle(unsafe { win::CreateEventW(null(), 1, 0, null()) });
    let write = event()?;
    let read = event()?;
    let channel = Channel { pipe: &pipe, event: &write };
    let wait = status::remaining(deadline, interrupt)?.as_millis().max(1) as u32;
    let count = channel.transfer(wait, |pipe, count, overlap| unsafe { win::WriteFile(pipe, wire.as_ptr().cast(), wire.len() as u32, count, overlap) });
    if matches!(count, Ok(count) if count == wire.len()) {
        let channel = Channel { pipe: &pipe, event: &read };
        return status::read_reply(BufReader::new(channel), deadline, interrupt, selection);
    }
    Ok(None)
}

fn token_user(process: RawHandle) -> io::Result<Vec<usize>> {
    const TOKEN_QUERY: u32 = 0x0008;
    const TOKEN_USER: u32 = 1;
    const MAX_TOKEN_BYTES: u32 = 4096;
    let mut token = null_mut();
    if unsafe { win::OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 { return Err(io::Error::last_os_error()); }
    let token = last_handle(token)?;
    let mut length = 0;
    unsafe { win::GetTokenInformation(token.as_raw_handle(), TOKEN_USER, null_mut(), 0, &mut length); }
    if !(std::mem::size_of::<win::TokenUser>() as u32..=MAX_TOKEN_BYTES).contains(&length) {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    let mut data = vec![0usize; (length as usize).div_ceil(std::mem::size_of::<usize>())];
    if unsafe { win::GetTokenInformation(token.as_raw_handle(), TOKEN_USER, data.as_mut_ptr().cast(), length, &mut length) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(data)
}

fn same_account(pipe: &File) -> io::Result<bool> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    let mut pid = 0;
    let pipe = pipe.as_raw_handle();
    if unsafe { win::GetNamedPipeServerProcessId(pipe, &mut pid) } == 0 { return Err(io::Error::last_os_error()); }
    let server = last_handle(unsafe { win::OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) })?;
    let owner = token_user(server.as_raw_handle())?;
    let ours = token_user(unsafe { win::GetCurrentProcess() })?;
    let owner_user = unsafe { &*owner.as_ptr().cast::<win::TokenUser>() };
    let our_user = unsafe { &*ours.as_ptr().cast::<win::TokenUser>() };
    let mut current_pid = 0;
    if unsafe { win::GetNamedPipeServerProcessId(pipe, &mut current_pid) } == 0 { return Err(io::Error::last_os_error()); }
    Ok(pid == current_pid && unsafe { win::EqualSid(owner_user.sid, our_user.sid) } != 0)
}

struct Channel<'a> {
    pipe: &'a File,
    event: &'a OwnedHandle,
}

impl Channel<'_> {
    fn transfer(&self, timeout_ms: u32, action: impl FnOnce(RawHandle, *mut u32, *mut win::Overlapped) -> i32) -> io::Result<usize> {
        let handle = self.pipe.as_raw_handle();
        let event = self.event.as_raw_handle();
        let mut overlap = win::Overlapped { internal: 0, internal_high: 0, offset: [0; 2], event };
        let mut count = 0u32;
        if unsafe { win::ResetEvent(event) } == 0 { return Err(io::Error::last_os_error()); }
        if action(handle, &mut count, &mut overlap) != 0 { return Ok(count as usize); }
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_IO_PENDING) { return Err(error); }
        let wait = unsafe { win::WaitForSingleObject(event, timeout_ms) };
        let wait_error = match wait {
            WAIT_OBJECT => None,
            WAIT_TIMEOUT => Some(io::Error::from(io::ErrorKind::TimedOut)),
            _ => Some(io::Error::last_os_error()),
        };
        if wait_error.is_some() { unsafe { win::CancelIoEx(handle, &mut overlap); } }
        if unsafe { win::GetOverlappedResult(handle, &mut overlap, &mut count, 1) } != 0 { return Ok(count as usize); }
        Err(wait_error.unwrap_or_else(io::Error::last_os_error))
    }
}

impl Read for Channel<'_> {
    fn read(&mut self, data: &mut [u8]) -> io::Result<usize> {
        let length = data.len().min(u32::MAX as usize) as u32;
        match self.transfer(100, |pipe, count, overlap| unsafe { win::ReadFile(pipe, data.as_mut_ptr().cast(), length, count, overlap) }) {
            Err(error) if matches!(error.raw_os_error(), Some(109 | 233)) => Ok(0),
            result => result,
        }
    }
}
