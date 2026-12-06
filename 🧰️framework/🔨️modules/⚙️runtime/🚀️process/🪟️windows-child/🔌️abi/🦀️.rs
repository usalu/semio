//! 🔌️ Windows Job Object process ABI.
#![allow(dead_code)]

use std::ffi::c_void;
pub type Handle = *mut c_void;
#[repr(C)]
pub struct Basic { pub per_process_user_time: i64, pub per_job_user_time: i64, pub flags: u32, pub minimum_working_set: usize, pub maximum_working_set: usize, pub active_process_limit: u32, pub affinity: usize, pub priority_class: u32, pub scheduling_class: u32 }
#[repr(C)]
pub struct Io { pub counters: [u64; 6] }
#[repr(C)]
pub struct Extended { pub basic: Basic, pub io: Io, pub process_memory_limit: usize, pub job_memory_limit: usize, pub peak_process_memory_used: usize, pub peak_job_memory_used: usize }
#[repr(C)]
pub struct Accounting {
    pub times: [i64; 4],
    pub page_faults: u32,
    pub total_processes: u32,
    pub active_processes: u32,
    pub terminated_processes: u32,
}
pub const BASIC_ACCOUNTING_INFORMATION: i32 = 1;
pub const LIMIT_ACTIVE_PROCESS: u32 = 0x8;
pub const LIMIT_JOB_MEMORY: u32 = 0x200;
pub const LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
pub const LIMIT_SILENT_BREAKAWAY_OK: u32 = 0x1000;
pub const EXTENDED_LIMIT_INFORMATION: i32 = 9;
pub const PROCESS_SET_QUOTA_TERMINATE: u32 = 0x0100 | 0x0001;
#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Handle;
    pub fn SetInformationJobObject(job: Handle, class: i32, information: *mut c_void, length: u32) -> i32;
    pub fn QueryInformationJobObject(job: Handle, class: i32, information: *mut c_void, length: u32, returned: *mut u32) -> i32;
    pub fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
    pub fn TerminateJobObject(job: Handle, code: u32) -> i32;
    pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    pub fn CloseHandle(handle: Handle) -> i32;
}
