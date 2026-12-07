//! 🚰️ Suspended, Job-contained clipboard child and polling pipe.
use std::ffi::c_void;
use std::io;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

type Handle = *mut c_void;
const INVALID: Handle = -1isize as Handle;
const CREATE_SUSPENDED: u32 = 0x4;
const CREATE_NO_WINDOW: u32 = 0x08000000;
const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x00080000;
const STARTF_USESTDHANDLES: u32 = 0x100;
const HANDLE_FLAG_INHERIT: u32 = 1;
const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION: u32 = 9;
const JOB_LIMIT_ACTIVE_PROCESS: u32 = 0x8;
const JOB_LIMIT_PROCESS_MEMORY: u32 = 0x100;
const JOB_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
const PROC_THREAD_ATTRIBUTE_HANDLE_LIST: usize = 0x00020002;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const ERROR_BROKEN_PIPE: i32 = 109;
const CHILD_MEMORY_LIMIT: usize = 256 * 1024 * 1024;

#[repr(C)]
struct SecurityAttributes { length: u32, descriptor: *mut c_void, inherit: i32 }
#[repr(C)]
struct StartupInfo { cb: u32, reserved: *mut u16, desktop: *mut u16, title: *mut u16, x: u32, y: u32, x_size: u32, y_size: u32, x_chars: u32, y_chars: u32, fill: u32, flags: u32, show: u16, reserved_bytes: u16, reserved_ptr: *mut u8, stdin: Handle, stdout: Handle, stderr: Handle }
#[repr(C)]
struct StartupInfoEx { startup: StartupInfo, attributes: *mut c_void }
#[repr(C)]
struct ProcessInformation { process: Handle, thread: Handle, process_id: u32, thread_id: u32 }
#[repr(C)]
struct BasicLimits { process_time: i64, job_time: i64, flags: u32, minimum_working_set: usize, maximum_working_set: usize, active_processes: u32, affinity: usize, priority: u32, scheduling: u32 }
#[repr(C)]
struct IoCounters { read_ops: u64, write_ops: u64, other_ops: u64, read_bytes: u64, write_bytes: u64, other_bytes: u64 }
#[repr(C)]
struct ExtendedLimits { basic: BasicLimits, io: IoCounters, process_memory: usize, job_memory: usize, peak_process_memory: usize, peak_job_memory: usize }
#[repr(align(16))]
struct AttributeBuffer([u8; 1024]);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreatePipe(read: *mut Handle, write: *mut Handle, attributes: *mut SecurityAttributes, size: u32) -> i32;
    fn SetHandleInformation(handle: Handle, mask: u32, flags: u32) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn CreateFileW(name: *const u16, access: u32, share: u32, attributes: *mut SecurityAttributes, disposition: u32, flags: u32, template: Handle) -> Handle;
    fn CreateJobObjectW(attributes: *mut SecurityAttributes, name: *const u16) -> Handle;
    fn SetInformationJobObject(job: Handle, class: u32, info: *const c_void, length: u32) -> i32;
    fn InitializeProcThreadAttributeList(list: *mut c_void, count: u32, flags: u32, size: *mut usize) -> i32;
    fn UpdateProcThreadAttribute(list: *mut c_void, flags: u32, attribute: usize, value: *mut c_void, size: usize, previous: *mut c_void, returned: *mut usize) -> i32;
    fn DeleteProcThreadAttributeList(list: *mut c_void);
    fn CreateProcessW(application: *const u16, command: *mut u16, process_attributes: *mut SecurityAttributes, thread_attributes: *mut SecurityAttributes, inherit: i32, flags: u32, environment: *mut c_void, directory: *const u16, startup: *mut StartupInfo, info: *mut ProcessInformation) -> i32;
    fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    fn ResumeThread(thread: Handle) -> u32;
    fn TerminateProcess(process: Handle, code: u32) -> i32;
    fn TerminateJobObject(job: Handle, code: u32) -> i32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(process: Handle, code: *mut u32) -> i32;
    fn PeekNamedPipe(pipe: Handle, buffer: *mut c_void, size: u32, read: *mut u32, available: *mut u32, left: *mut u32) -> i32;
    fn ReadFile(file: Handle, buffer: *mut c_void, size: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
}

struct OwnedHandle(Handle);
impl OwnedHandle {
    fn new(raw: Handle) -> io::Result<Self> { if raw.is_null() || raw == INVALID { Err(io::Error::last_os_error()) } else { Ok(Self(raw)) } }
}
impl Drop for OwnedHandle { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
struct Attributes(*mut c_void);
impl Drop for Attributes { fn drop(&mut self) { unsafe { DeleteProcThreadAttributeList(self.0); } } }

pub(super) struct ChildPipe { process: OwnedHandle, job: OwnedHandle, read: OwnedHandle }
unsafe impl Send for ChildPipe {}

impl ChildPipe {
    pub fn spawn(executable: &[u16]) -> io::Result<Self> {
        Self::spawn_with_argument(executable, super::WINDOWS_CLIPBOARD_READ_FLAG)
    }

    fn spawn_with_argument(executable: &[u16], argument: &str) -> io::Result<Self> {
        if executable.last() != Some(&0) || executable.len() > 32700 || !argument.is_ascii() || argument.len() > 32 { return Err(io::Error::other("invalid clipboard helper command")); }
        let mut security = SecurityAttributes { length: size_of::<SecurityAttributes>() as u32, descriptor: null_mut(), inherit: 1 };
        let (mut read, mut write) = (null_mut(), null_mut());
        if unsafe { CreatePipe(&mut read, &mut write, &mut security, 0) } == 0 { return Err(io::Error::last_os_error()); }
        let (read, write) = (OwnedHandle::new(read)?, OwnedHandle::new(write)?);
        if unsafe { SetHandleInformation(read.0, HANDLE_FLAG_INHERIT, 0) } == 0 { return Err(io::Error::last_os_error()); }
        let nul: [u16; 4] = [78, 85, 76, 0];
        let null_file = OwnedHandle::new(unsafe { CreateFileW(nul.as_ptr(), 0xc0000000, 3, &mut security, 3, 0, null_mut()) })?;
        let job = OwnedHandle::new(unsafe { CreateJobObjectW(null_mut(), null()) })?;
        let mut limits: ExtendedLimits = unsafe { zeroed() };
        limits.basic.flags = JOB_LIMIT_ACTIVE_PROCESS | JOB_LIMIT_PROCESS_MEMORY | JOB_LIMIT_KILL_ON_JOB_CLOSE;
        limits.basic.active_processes = 1;
        limits.process_memory = CHILD_MEMORY_LIMIT;
        if unsafe { SetInformationJobObject(job.0, JOB_OBJECT_EXTENDED_LIMIT_INFORMATION, (&limits as *const ExtendedLimits).cast(), size_of::<ExtendedLimits>() as u32) } == 0 { return Err(io::Error::last_os_error()); }
        let mut attribute_size = 0usize;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut attribute_size); }
        if attribute_size == 0 || attribute_size > size_of::<AttributeBuffer>() { return Err(io::Error::other("clipboard handle list exceeds fixed capacity")); }
        let mut storage = AttributeBuffer([0; 1024]);
        let attributes = storage.0.as_mut_ptr().cast::<c_void>();
        if unsafe { InitializeProcThreadAttributeList(attributes, 1, 0, &mut attribute_size) } == 0 { return Err(io::Error::last_os_error()); }
        let _attributes = Attributes(attributes);
        let mut handles = [write.0, null_file.0];
        if unsafe { UpdateProcThreadAttribute(attributes, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles.as_mut_ptr().cast(), size_of::<[Handle; 2]>(), null_mut(), null_mut()) } == 0 { return Err(io::Error::last_os_error()); }
        let mut command = [0u16; 32768];
        let path = &executable[..executable.len() - 1];
        command[0] = b'"' as u16;
        command[1..1 + path.len()].copy_from_slice(path);
        let mut at = 1 + path.len();
        command[at] = b'"' as u16; at += 1;
        command[at] = b' ' as u16; at += 1;
        for byte in argument.bytes() { command[at] = byte as u16; at += 1; }
        let mut startup: StartupInfoEx = unsafe { zeroed() };
        startup.startup.cb = size_of::<StartupInfoEx>() as u32;
        startup.startup.flags = STARTF_USESTDHANDLES;
        startup.startup.stdin = null_file.0;
        startup.startup.stdout = write.0;
        startup.startup.stderr = null_file.0;
        startup.attributes = attributes;
        let mut info: ProcessInformation = unsafe { zeroed() };
        if unsafe { CreateProcessW(executable.as_ptr(), command.as_mut_ptr(), null_mut(), null_mut(), 1, CREATE_SUSPENDED | CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT, null_mut(), null(), &mut startup.startup, &mut info) } == 0 { return Err(io::Error::last_os_error()); }
        let process = OwnedHandle::new(info.process)?;
        let thread = OwnedHandle::new(info.thread)?;
        if unsafe { AssignProcessToJobObject(job.0, process.0) } == 0 {
            let error = io::Error::last_os_error();
            unsafe { TerminateProcess(process.0, 1); }
            return Err(error);
        }
        if unsafe { ResumeThread(thread.0) } == u32::MAX { return Err(io::Error::last_os_error()); }
        Ok(Self { process, job, read })
    }

    pub fn read(&mut self, destination: &mut [u8]) -> io::Result<Option<usize>> {
        let mut available = 0u32;
        if unsafe { PeekNamedPipe(self.read.0, null_mut(), 0, null_mut(), &mut available, null_mut()) } == 0 {
            let error = io::Error::last_os_error();
            return if error.raw_os_error() == Some(ERROR_BROKEN_PIPE) { Ok(Some(0)) } else { Err(error) };
        }
        if available == 0 { return Ok(None); }
        let count = destination.len().min(available as usize).min(u32::MAX as usize) as u32;
        let mut read = 0u32;
        if unsafe { ReadFile(self.read.0, destination.as_mut_ptr().cast(), count, &mut read, null_mut()) } == 0 { return Err(io::Error::last_os_error()); }
        Ok(Some(read as usize))
    }

    pub fn poll_exit(&mut self) -> io::Result<Option<bool>> {
        match unsafe { WaitForSingleObject(self.process.0, 0) } {
            WAIT_TIMEOUT => Ok(None),
            WAIT_OBJECT_0 => { let mut code = 0; if unsafe { GetExitCodeProcess(self.process.0, &mut code) } == 0 { Err(io::Error::last_os_error()) } else { Ok(Some(code == 0)) } }
            _ => Err(io::Error::last_os_error()),
        }
    }

    pub fn kill(&mut self) -> io::Result<()> {
        if unsafe { TerminateJobObject(self.job.0, 1) } == 0 { return Err(io::Error::last_os_error()); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use std::time::{Duration, Instant};

    #[test]
    fn contained_child_polls_pipe_and_exits_without_clipboard() {
        let mut executable: Vec<u16> = std::env::current_exe().unwrap().as_os_str().encode_wide().collect();
        executable.push(0);
        let mut child = ChildPipe::spawn_with_argument(&executable, "--help").unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut bytes = 0usize;
        let mut buffer = [0u8; 1024];
        loop {
            match child.read(&mut buffer).unwrap() {
                Some(0) => break,
                Some(count) => bytes += count,
                None => { assert!(Instant::now() < deadline, "child pipe deadline"); std::thread::sleep(Duration::from_millis(5)); }
            }
        }
        loop {
            if let Some(success) = child.poll_exit().unwrap() { assert!(success); break; }
            assert!(Instant::now() < deadline, "child exit deadline");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(bytes > 0);
    }
}
