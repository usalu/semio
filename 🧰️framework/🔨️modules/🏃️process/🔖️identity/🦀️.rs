//! 🔖 Samples process creation time and machine boot time from local operating system counters.
#[cfg(any(test, target_os = "macos"))]
#[path = "🌲️owned-descendants/🦀️.rs"]
mod tree_peak;
#[cfg(target_os = "macos")]
pub use tree_peak::OwnedChildTree;

#[path = "🔗️peer/🦀️.rs"]
pub mod socket_peer;

use std::sync::OnceLock;
use std::time::{SystemTime,UNIX_EPOCH};
#[cfg(target_os="linux")]
use std::fs;

fn wall_ms() -> Option<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis().try_into().ok()
}

#[cfg(target_os="linux")]
fn read_boot_epoch() -> Option<u64> {
    let stat=fs::read_to_string("/proc/stat").ok()?;
    stat.lines().find_map(|line| line.strip_prefix("btime ")?.parse::<u64>().ok())?.checked_mul(1000)
}

#[cfg(target_os="macos")]
fn read_boot_epoch() -> Option<u64> {
    use std::ffi::{c_char,c_void};
    #[repr(C)]
    struct Timeval { seconds:i64, micros:i32 }
    unsafe extern "C" {
        fn sysctlbyname(name:*const c_char,old:*mut c_void,size:*mut usize,new:*const c_void,length:usize)->i32;
    }
    let mut time=Timeval { seconds:0,micros:0 };
    let mut size=size_of::<Timeval>();
    let rc=unsafe { sysctlbyname(c"kern.boottime".as_ptr(),(&mut time as *mut Timeval).cast(),&mut size,std::ptr::null(),0) };
    if rc!=0 || size!=size_of::<Timeval>() || !(0..1_000_000).contains(&time.micros) { return None; }
    u64::try_from(time.seconds).ok()?.checked_mul(1000)?.checked_add(time.micros as u64/1000)
}

#[cfg(windows)]
fn read_boot_epoch() -> Option<u64> {
    let boot=wall_ms()?.checked_sub(uptime()?)?;
    Some(boot.saturating_add(500)/1000*1000)
}

#[cfg(target_os="linux")]
fn read_boot_session() -> Option<String> { fs::read_to_string("/proc/sys/kernel/random/boot_id").ok() }

#[cfg(target_os="macos")]
fn read_boot_session() -> Option<String> {
    use std::ffi::{c_char,c_void};
    unsafe extern "C" {
        fn sysctlbyname(name:*const c_char,old:*mut c_void,size:*mut usize,new:*const c_void,length:usize)->i32;
    }
    let mut value=[0u8;64];
    let mut size=value.len();
    let rc=unsafe { sysctlbyname(c"kern.bootsessionuuid".as_ptr(),value.as_mut_ptr().cast(),&mut size,std::ptr::null(),0) };
    if rc!=0 || size==0 || size>value.len() { return None; }
    String::from_utf8(value[..size-1].to_vec()).ok()
}

#[cfg(not(any(target_os="linux",target_os="macos")))]
fn read_boot_session() -> Option<String> { None }

/// 🆔️ The identity of the running boot session, `None` where none is readable (Windows): equal between the processes of one boot, different after every reboot, unmoved by the wall clock.
/// @see ./🧬️schema/🔣️.json `BootSession`
pub fn boot_session() -> Option<String> {
    let value=read_boot_session()?.trim().to_ascii_lowercase();
    (value.len()==36 && value.bytes().enumerate().all(|(index,byte)| if matches!(index,8|13|18|23) { byte==b'-' } else { byte.is_ascii_hexdigit() })).then_some(value)
}

/// 🥾 Returns this boot’s epoch anchor, retaining only successful kernel observations.
pub fn boot_epoch() -> Option<u64> {
    static BOOT: OnceLock<u64> = OnceLock::new();
    if let Some(value)=BOOT.get() { return Some(*value); }
    let sampled=read_boot_epoch().filter(|ms| *ms>0)?;
    Some(*BOOT.get_or_init(|| sampled))
}

/// 🪪 A positive process birth and the observer's boot and wall clocks, in epoch milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerObservation {
    pub pid: u64,
    pub start_ms: u64,
    pub boot_at_ms: u64,
    pub now_ms: u64,
}

/// 🕰 Returns measured identity for a live PID. An unavailable observation confers no ownership.
pub fn observe(pid: u64) -> Option<OwnerObservation> {
    if pid == 0 || pid > u64::from(u32::MAX) { return None; }
    let boot_at_ms=boot_epoch()?;
    let start_ms=process_start(pid)?;
    let now_ms=wall_ms()?;
    if start_ms==0 || start_ms>now_ms { return None; }
    Some(OwnerObservation { pid, start_ms, boot_at_ms, now_ms })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AncestorObservation {
    pub owner: OwnerObservation,
    pub direct: bool,
}

/// 🔗 A live process's kernel-observed parent and birth in epoch milliseconds.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Birth { pub parent: u64, pub start_ms: u64 }

/// 🪢 Reads a positive process birth and its current parent in one observation.
pub fn observe_process_link(pid: u64) -> Option<Birth> {
    process_birth(pid, true).filter(|link| link.start_ms > 0)
}

/// 🧬 Positively observes a current strict ancestor, rechecking every parent edge and birth.
pub fn observe_ancestor(pid: u64) -> Option<AncestorObservation> {
    let own = u64::from(std::process::id());
    if pid == 0 || pid == own || pid > u64::from(u32::MAX) { return None; }
    ancestry(own, pid, &|pid| process_birth(pid, true), boot_epoch()?, wall_ms()?)
}

fn ancestry(own: u64, target: u64, sample: &dyn Fn(u64) -> Option<Birth>, boot_at_ms: u64, now_ms: u64) -> Option<AncestorObservation> {
    let mut previous = now_ms;
    let mut next = own;
    let mut chain = Vec::new();
    for _ in 0..64 {
        let birth = sample(next)?;
        if birth.start_ms == 0 || birth.start_ms > previous { return None; }
        chain.push((next, birth));
        if next == target {
            if chain.iter().rev().any(|&(pid, seen)| sample(pid) != Some(seen)) { return None; }
            let owner = OwnerObservation { pid: target, start_ms: birth.start_ms, boot_at_ms, now_ms };
            return Some(AncestorObservation { owner, direct: chain.len() == 2 });
        }
        if birth.parent == 0 || chain.iter().any(|(pid, _)| *pid == birth.parent) { return None; }
        previous = birth.start_ms;
        next = birth.parent;
    }
    None
}

/// 🕳️ Distinguishes an absent PID from an unavailable birth observation.
#[cfg(unix)]
pub fn process_is_absent(pid: u64) -> bool {
    unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
    let Ok(pid) = i32::try_from(pid) else { return false; };
    pid > 0 && unsafe { kill(pid, 0) } != 0 && std::io::Error::last_os_error().raw_os_error() == Some(3)
}

/// 🪟 Distinguishes a missing or exited process from a process whose handle is restricted.
#[cfg(windows)]
pub fn process_is_absent(pid: u64) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, id: u32) -> *mut c_void;
        fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const ERROR_INVALID_PARAMETER: i32 = 87;
    const WAIT_OBJECT_0: u32 = 0;
    let Ok(pid) = u32::try_from(pid) else { return false; };
    if pid == 0 { return false; }
    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return std::io::Error::last_os_error().raw_os_error() == Some(ERROR_INVALID_PARAMETER);
    }
    let status = unsafe { WaitForSingleObject(handle, 0) };
    unsafe { CloseHandle(handle); }
    status == WAIT_OBJECT_0
}

pub fn process_start(pid: u64) -> Option<u64> { process_birth(pid, false).map(|process| process.start_ms) }

#[cfg(target_os="linux")]
fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    if pid==0 { return None; }
    unsafe extern "C"{fn sysconf(name:i32)->std::ffi::c_long;}
    let stat=fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let (_,fields)=stat.rsplit_once(')')?;
    let mut fields=fields.split_whitespace();
    if matches!(fields.next()?, "Z" | "X" | "x") { return None; }
    let parent=fields.next()?.parse().ok()?;
    let start=fields.nth(17)?.parse::<u64>().ok()?;
    let hertz=u64::try_from(unsafe{sysconf(2)}).ok().filter(|&value|value>0)?;
    let start_ms=boot_epoch()?.checked_add(start.checked_mul(1000)?/hertz)?;
    Some(Birth { parent, start_ms })
}

#[cfg(target_os="macos")]
fn process_birth(pid:u64,_ancestry:bool)->Option<Birth>{
    if pid==0 { return None; }
    use std::ffi::c_void;
    #[repr(C)]
    struct Process { ids:[u32;12],names:[u8;48],groups:[u32;6],seconds:u64,microseconds:u64 }
    unsafe extern "C"{fn proc_pidinfo(pid:i32,flavor:i32,arg:u64,buffer:*mut c_void,size:i32)->i32;}
    let mut process=Process{ids:[0;12],names:[0;48],groups:[0;6],seconds:0,microseconds:0};
    let size=size_of::<Process>() as i32;
    let read=unsafe{proc_pidinfo(i32::try_from(pid).ok()?,3,0,(&mut process as *mut Process).cast(),size)};
    if read!=size || process.seconds==0 || process.ids[1]==5 || u64::from(process.ids[3])!=pid { return None; }
    let start_ms=process.seconds.checked_mul(1000)?.checked_add(process.microseconds/1000)?;
    Some(Birth { parent:u64::from(process.ids[4]), start_ms })
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime { low: u32, high: u32 }

#[cfg(windows)]
impl FileTime {
    fn ticks(self) -> u64 { u64::from(self.high) << 32 | u64::from(self.low) }
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut std::ffi::c_void;
    fn GetProcessTimes(process: *mut std::ffi::c_void, creation: *mut FileTime, exit: *mut FileTime,
        kernel: *mut FileTime, user: *mut FileTime) -> i32;
}

#[cfg(windows)]
fn process_birth(pid: u64, ancestry: bool) -> Option<Birth> {
    if pid==0 { return None; }
    use std::ffi::c_void;
    #[repr(C)]
    struct BasicProcessInfo { status:i32, peb:*mut c_void, affinity:usize, base_priority:i32, id:usize, parent:usize }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, id: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    type Query=unsafe extern "system" fn(*mut c_void,u32,*mut c_void,u32,*mut u32)->i32;
    static QUERY:OnceLock<Option<Query>>=OnceLock::new();
    #[link(name="kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name:*const u16)->*mut c_void;
        fn GetProcAddress(module:*mut c_void,name:*const core::ffi::c_char)->*mut c_void;
    }
    let query=if ancestry {
        Some((*QUERY.get_or_init(|| {
            let name:Vec<u16>="ntdll.dll".encode_utf16().chain([0]).collect();
            let module=unsafe { GetModuleHandleW(name.as_ptr()) };
            if module.is_null() { return None; }
            let address=unsafe { GetProcAddress(module,c"NtQueryInformationProcess".as_ptr()) };
            (!address.is_null()).then(||unsafe { std::mem::transmute::<*mut c_void,Query>(address) })
        }))?)
    } else { None };
    let handle = unsafe { OpenProcess(0x1000, 0, u32::try_from(pid).ok()?) };
    if handle.is_null() { return None; }
    let mut times = [FileTime::default(); 4];
    let [creation, exit, kernel, user] = &mut times;
    let status = unsafe { GetProcessTimes(handle, creation, exit, kernel, user) };
    let mut info: BasicProcessInfo = unsafe { std::mem::zeroed() };
    let mut written=0;
    let length=size_of::<BasicProcessInfo>() as u32;
    let queried=query.is_none_or(|query| unsafe {
        query(handle,0,(&mut info as *mut BasicProcessInfo).cast(),length,&mut written)
    }>=0 && written==length && info.id as u64==pid);
    unsafe { CloseHandle(handle); }
    if status == 0 || exit.ticks() != 0 || !queried { return None; }
    let start_ms=(creation.ticks() / 10_000).checked_sub(11_644_473_600_000)?;
    Some(Birth { parent:info.parent as u64,start_ms })
}

#[cfg(target_os="linux")]
pub fn uptime()->Option<u64>{
    let text=fs::read_to_string("/proc/uptime").ok()?;
    Some((text.split_whitespace().next()?.parse::<f64>().ok()?*1000.).floor() as u64)
}
#[cfg(target_os="macos")]
pub fn uptime()->Option<u64>{
    #[repr(C)]
    struct Timebase { numerator:u32, denominator:u32 }
    unsafe extern "C"{fn mach_continuous_time()->u64;fn mach_timebase_info(info:*mut Timebase)->i32;}
    let mut time=Timebase{numerator:0,denominator:0};
    if unsafe{mach_timebase_info(&mut time)}!=0||time.denominator==0{return None;}
    let ns=u128::from(unsafe{mach_continuous_time()})*u128::from(time.numerator)/u128::from(time.denominator);
    u64::try_from(ns/1_000_000).ok()
}
#[cfg(windows)]
pub fn uptime()->Option<u64>{
    #[link(name="kernel32")]
    unsafe extern "system"{fn GetTickCount64()->u64;}
    Some(unsafe{GetTickCount64()})
}

/// ⚙️ The user and system CPU time this process has used so far, in microseconds, from the operating system's own accounting.
#[cfg(unix)]
pub fn cpu_microseconds()->Option<u64>{
    unsafe extern "C"{fn getrusage(who:i32,usage:*mut [i64;18])->i32;}
    let mut usage=[0i64;18];
    if unsafe{getrusage(0,&mut usage)}!=0{return None;}
    let micros=|seconds:i64,fraction:i64|u64::try_from(seconds).ok()?.checked_mul(1_000_000)?.checked_add(u64::try_from(fraction&0xFFFF_FFFF).ok()?);
    micros(usage[0],usage[1])?.checked_add(micros(usage[2],usage[3])?)
}
/// ⚙️ The user and system CPU time this process has used so far, in microseconds, from the operating system's own accounting.
#[cfg(windows)]
pub fn cpu_microseconds()->Option<u64>{
    let [mut creation, mut exit, mut kernel, mut user] = [FileTime::default(); 4];
    if unsafe { GetProcessTimes(GetCurrentProcess(), &mut creation, &mut exit, &mut kernel, &mut user) } == 0 { return None; }
    Some(kernel.ticks().checked_add(user.ticks())? / 10)
}

#[path = "🌿️lineage/🦀️.rs"]
mod lineage;
pub use lineage::{ProcessTreeRelation, process_tree_relation};

#[cfg(test)]
#[path="🧪️tests/🕰️observation/🦀️.rs"]
mod tests;
