//! 🪞️ Samples the physical build host without running a child process.

#[cfg(target_os = "linux")]
pub fn memory() -> Option<(u64, Option<u64>)> {
    let facts = std::fs::read_to_string("/proc/meminfo").ok()?;
    let bytes = |key| facts.lines().find_map(|line| line.strip_prefix(key))?.split_whitespace().next()?.parse::<u64>().ok()?.checked_mul(1024);
    Some((bytes("MemTotal:")?, bytes("MemAvailable:")))
}

#[cfg(target_os = "macos")]
pub fn memory() -> Option<(u64, Option<u64>)> {
    use std::ffi::{c_char, c_void};
    unsafe extern "C" {
        fn sysctlbyname(name: *const c_char, old: *mut c_void, len: *mut usize, new: *const c_void, size: usize) -> i32;
        fn host_statistics64(host: u32, flavor: i32, words: *mut i32, count: *mut u32) -> i32;
        fn mach_host_self() -> u32;
        fn mach_port_deallocate(task: u32, port: u32) -> i32;
        static mach_task_self_: u32;
        fn getpagesize() -> i32;
    }
    let mut total = 0u64;
    let mut length = size_of::<u64>();
    let result = unsafe { sysctlbyname(c"hw.memsize".as_ptr(), (&mut total as *mut u64).cast(), &mut length, std::ptr::null(), 0) };
    if result != 0 || length != size_of::<u64>() { return None; }
    let mut statistics = [0u64; 64];
    let words = statistics.as_mut_ptr().cast::<i32>();
    let mut count = 128;
    let host = unsafe { mach_host_self() };
    let result = unsafe { host_statistics64(host, 4, words, &mut count) };
    unsafe { mach_port_deallocate(mach_task_self_, host) };
    let available = (result == 0 && (35..=128).contains(&count)).then(|| {
        let pages = unsafe { std::slice::from_raw_parts(words.cast::<u32>(), count as usize) };
        let speculative = u64::from(pages[23]);
        let free = u64::from(pages[0]).saturating_sub(speculative);
        let cached = (u64::from(pages[2]) + speculative).max(u64::from(pages[34]) + u64::from(pages[22]));
        (free + cached).saturating_mul(unsafe { getpagesize() } as u64)
    });
    Some((total, available))
}

#[cfg(windows)]
#[derive(Default)]
#[repr(C)]
pub(crate) struct WindowsMemory {
    length: u32,
    load: u32,
    pub(crate) total: u64,
    pub(crate) available: u64,
    commit: u64,
    pub(crate) commit_available: u64,
    virtual_total: u64,
    virtual_available: u64,
    extended_available: u64,
}

#[cfg(windows)]
pub(crate) fn windows_memory() -> Option<WindowsMemory> {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GlobalMemoryStatusEx(memory: *mut WindowsMemory) -> i32; }
    let mut memory = WindowsMemory { length: size_of::<WindowsMemory>() as u32, ..Default::default() };
    (unsafe { GlobalMemoryStatusEx(&mut memory) } != 0).then_some(memory)
}

#[cfg(windows)]
pub fn memory() -> Option<(u64, Option<u64>)> {
    let memory = windows_memory()?;
    Some((memory.total, Some(memory.available)))
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub fn memory() -> Option<(u64, Option<u64>)> { None }

#[cfg(target_os = "linux")]
pub fn cpu_count() -> Option<u64> {
    let stats = std::fs::read_to_string("/proc/stat").ok()?;
    Some(stats.lines().filter(|line| line.strip_prefix("cpu").and_then(|line| line.as_bytes().first()).is_some_and(u8::is_ascii_digit)).count().max(1) as u64)
}

#[cfg(target_os = "macos")]
pub fn cpu_count() -> Option<u64> {
    use std::ffi::{c_char, c_void};
    unsafe extern "C" { fn sysctlbyname(name: *const c_char, old: *mut c_void, len: *mut usize, new: *const c_void, size: usize) -> i32; }
    let mut total = 0u32;
    let mut size = size_of::<u32>();
    let result = unsafe { sysctlbyname(c"hw.logicalcpu".as_ptr(), (&mut total as *mut u32).cast(), &mut size, std::ptr::null(), 0) };
    (result == 0 && total > 0).then_some(u64::from(total))
}

#[cfg(windows)]
pub fn cpu_count() -> Option<u64> {
    #[link(name = "kernel32")]
    unsafe extern "system" { fn GetActiveProcessorCount(group: u16) -> u32; }
    let total = unsafe { GetActiveProcessorCount(u16::MAX) };
    (total > 0).then_some(u64::from(total))
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn cpu_count() -> Option<u64> { None }

/// 🧮️ The cumulative busy and total CPU ticks of the host (user, system and nice against all, without IO wait on Linux).
#[cfg(target_os = "macos")]
fn cpu_ticks() -> Option<(u64, u64)> {
    unsafe extern "C" {
        fn host_statistics(host: u32, flavor: i32, words: *mut i32, count: *mut u32) -> i32;
        fn mach_host_self() -> u32;
        fn mach_port_deallocate(task: u32, port: u32) -> i32;
        static mach_task_self_: u32;
    }
    let mut ticks = [0u32; 4];
    let mut count = 4u32;
    let host = unsafe { mach_host_self() };
    let result = unsafe { host_statistics(host, 3, ticks.as_mut_ptr().cast(), &mut count) };
    unsafe { mach_port_deallocate(mach_task_self_, host) };
    (result == 0 && count == 4).then(|| {
        let busy = u64::from(ticks[0]) + u64::from(ticks[1]) + u64::from(ticks[3]);
        (busy, busy + u64::from(ticks[2]))
    })
}

#[cfg(target_os = "linux")]
fn cpu_ticks() -> Option<(u64, u64)> {
    let stats = std::fs::read_to_string("/proc/stat").ok()?;
    let fields: Vec<u64> = stats.lines().next()?.strip_prefix("cpu")?.split_whitespace().filter_map(|word| word.parse().ok()).collect();
    if fields.len() < 4 { return None; }
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0);
    let total: u64 = fields.iter().take(8).sum();
    Some((total.saturating_sub(idle), total))
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
fn cpu_ticks() -> Option<(u64, u64)> { None }

/// 📈️ The cores our observed CPU use keeps busy: the busy share of the CPU ticks since the previous reading of this process (the first reading waits 100 ms for a second one), times the core count. IO wait and uninterruptible sleepers, which dominate the load average on a host busy with git and NFS, do not count.
#[cfg(unix)]
pub fn busy_cores() -> Option<f64> {
    use std::sync::Mutex;
    static PREVIOUS: Mutex<Option<(u64, u64)>> = Mutex::new(None);
    let cores = cpu_count()? as f64;
    let mut previous = PREVIOUS.lock().ok()?;
    let before = match *previous { Some(row) => row, None => { let first = cpu_ticks()?; std::thread::sleep(std::time::Duration::from_millis(100)); first } };
    let now = cpu_ticks()?;
    *previous = Some(now);
    let total = now.1.checked_sub(before.1).filter(|total| *total > 0)?;
    Some(now.0.saturating_sub(before.0) as f64 * cores / total as f64)
}

/// 📈️ The load the admission weighs against the cores: the observed busy cores, else the one-minute load average.
#[cfg(unix)]
pub fn load() -> Option<f64> {
    unsafe extern "C" { fn getloadavg(values: *mut f64, elements: i32) -> i32; }
    busy_cores().or_else(|| {
        let mut value = 0.0;
        (unsafe { getloadavg(&mut value, 1) } == 1).then_some(value)
    })
}

#[cfg(not(unix))]
pub fn load() -> Option<f64> { None }

