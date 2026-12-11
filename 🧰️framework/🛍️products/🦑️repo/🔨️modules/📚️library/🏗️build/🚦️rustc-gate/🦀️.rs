//! 🚦️ Machine-wide rustc admission: the `build.rustc` of `.cargo/config.toml`. Every compiler process of every Cargo run on the machine takes one slot of one shared pool before the real `rustc` starts, whatever `-j`, target directory, build directory or wrapper the Cargo run was given.
//! The slot is an OS file lock (`flock` / `LockFileEx`), so a dying compiler releases it in the same instant and no stale lease can exist; waiters queue first come first served on lock-held ticket files and print their position on stderr; a signal kills a waiter and its ticket vanishes with it.
//! @see ./🔣️policy.json
//! @see ./🧪️tests/🔣️.json
//! @see https://doc.rust-lang.org/cargo/reference/config.html#buildrustc

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const POLICY: &str = include_str!("🔣️policy.json");
const DIRECTORY_VARIABLE: &str = "SEMIO_RUSTC_GATE_DIR";
const SLOTS_VARIABLE: &str = "SEMIO_RUSTC_GATE_SLOTS";
const REAL_VARIABLE: &str = "SEMIO_RUSTC_GATE_REAL";
const TRACE_VARIABLE: &str = "SEMIO_RUSTC_GATE_TRACE";
const MEMORY_VARIABLE: &str = "SEMIO_RUSTC_GATE_MEMORY_MB";

/// 📖️ One number of the flat policy document.
pub fn number(document: &str, key: &str) -> u64 {
    let needle = format!("\"{key}\"");
    let at = document.find(&needle).unwrap_or_else(|| panic!("rustc gate policy lacks {key}")) + needle.len();
    let rest = document[at..].trim_start().trim_start_matches(':').trim_start();
    rest.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or_else(|_| panic!("rustc gate policy {key} is not a number"))
}

fn policy(key: &str) -> u64 { number(POLICY, key) }

/// 🧮️ The machine-wide number of concurrent compilers: the override, else one per `per_slot` hardware threads, never fewer than one.
pub fn slot_count(cores: u64, per_slot: u64, forced: Option<u64>) -> u64 { forced.unwrap_or(cores / per_slot.max(1)).max(1) }

/// 🧮️ The memory that stays free for the rest of the machine: a share of the physical memory between a minimum and a maximum.
pub fn floor_megabytes(total: u64, basis_points: u64, minimum: u64, maximum: u64) -> u64 { (total * basis_points / 10_000).clamp(minimum, maximum.max(minimum)) }

/// 🧮️ Whether the slot with this index may start: the first slot always (a lone compiler can never starve), every further one only while the available memory covers the floor and one more compiler.
pub fn memory_admits(available: Option<u64>, floor: u64, estimate: u64, index: u64) -> bool { index == 0 || available.is_none_or(|free| free >= floor + estimate) }

/// 🧮️ Whether this invocation only asks the compiler a question (Cargo's `-vV` and `--print` probes, `--help`): those never compile and never wait.
pub fn passthrough(arguments: &[String]) -> bool {
    arguments.is_empty() || arguments.iter().any(|argument| matches!(argument.as_str(), "-vV" | "-V" | "--version" | "-h" | "--help") || argument == "--print" || argument.starts_with("--print="))
}

/// 🧮️ The ticket file name: arrival time first, so the byte order of the names is the queue order.
pub fn ticket_name(nanoseconds: u128, pid: u32) -> String { format!("{nanoseconds:039}-{pid:010}") }

/// 🧮️ How many live tickets stand before this one; `tickets` is `(name, alive)` in any order.
pub fn position(tickets: &[(String, bool)], mine: &str) -> usize { tickets.iter().filter(|(name, alive)| *alive && name.as_str() < mine).count() }

/// 🧮️ The poll interval of a waiter: doubles from the minimum to the maximum with the number of polls.
pub fn poll_milliseconds(polls: u32, minimum: u64, maximum: u64) -> u64 { minimum.saturating_mul(1u64 << polls.min(16)).min(maximum) }

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;
    #[repr(C)]
    struct MemoryStatus { length: u32, load: u32, total: u64, available: u64, total_page: u64, available_page: u64, total_virtual: u64, available_virtual: u64, available_extended: u64 }
    #[repr(C)]
    struct BasicLimit { process_time: i64, job_time: i64, flags: u32, minimum: usize, maximum: usize, active: u32, affinity: usize, priority: u32, scheduling: u32 }
    #[repr(C)]
    struct ExtendedLimit { basic: BasicLimit, counters: [u64; 6], process_memory: usize, job_memory: usize, peak_process: usize, peak_job: usize }
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut MemoryStatus) -> i32;
        fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> isize;
        fn SetInformationJobObject(job: isize, class: u32, information: *const c_void, length: u32) -> i32;
        fn AssignProcessToJobObject(job: isize, process: isize) -> i32;
    }

    /// 🧠️ Total and available memory in megabytes; available is the smaller of the physical and the commit headroom.
    pub fn memory() -> Option<(u64, u64)> {
        let mut status = MemoryStatus { length: size_of::<MemoryStatus>() as u32, load: 0, total: 0, available: 0, total_page: 0, available_page: 0, total_virtual: 0, available_virtual: 0, available_extended: 0 };
        (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then(|| (status.total >> 20, status.available.min(status.available_page) >> 20))
    }

    /// 🪢️ Ties the child's lifetime to this process: when the gate dies the compiler dies with it, so a slot is never held by an unadmitted orphan.
    pub fn bind_lifetime(child: &std::process::Child) {
        use std::os::windows::io::AsRawHandle;
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job == 0 { return; }
        let mut limit: ExtendedLimit = unsafe { std::mem::zeroed() };
        limit.basic.flags = 0x2000;
        unsafe {
            SetInformationJobObject(job, 9, (&raw const limit).cast(), size_of::<ExtendedLimit>() as u32);
            AssignProcessToJobObject(job, child.as_raw_handle() as isize);
        }
    }

}

#[cfg(target_os = "linux")]
mod platform {
    /// 🧠️ Total and available memory in megabytes from the kernel's own estimate.
    pub fn memory() -> Option<(u64, u64)> {
        let text = std::fs::read_to_string("/proc/meminfo").ok()?;
        let field = |name: &str| text.lines().find_map(|line| line.strip_prefix(name)?.trim().trim_end_matches("kB").trim().parse::<u64>().ok()).map(|kilobytes| kilobytes >> 10);
        Some((field("MemTotal:")?, field("MemAvailable:")?))
    }
    pub fn handover(file: &std::fs::File) { super::unix_handover(file) }
}

#[cfg(target_os = "macos")]
mod platform {
    use std::ffi::{c_char, c_void};
    unsafe extern "C" { fn sysctlbyname(name: *const c_char, old: *mut c_void, length: *mut usize, new: *const c_void, new_length: usize) -> i32; }
    fn read<T: Default + Copy>(name: &[u8]) -> Option<T> {
        let mut value = T::default();
        let mut length = size_of::<T>();
        (unsafe { sysctlbyname(name.as_ptr().cast(), (&raw mut value).cast(), &mut length, std::ptr::null(), 0) } == 0).then_some(value)
    }

    /// 🧠️ Total and available memory in megabytes: free, speculative and purgeable pages count as available.
    pub fn memory() -> Option<(u64, u64)> {
        let total: u64 = read(b"hw.memsize\0")?;
        let page: u64 = read::<u32>(b"hw.pagesize\0").map(u64::from).unwrap_or(16384);
        let pages: u64 = [b"vm.page_free_count\0".as_slice(), b"vm.page_speculative_count\0", b"vm.page_purgeable_count\0"].iter().filter_map(|name| read::<u32>(name)).map(u64::from).sum();
        Some((total >> 20, pages * page >> 20))
    }
    pub fn handover(file: &std::fs::File) { super::unix_handover(file) }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
mod platform {
    pub fn memory() -> Option<(u64, u64)> { None }
    pub fn handover(file: &std::fs::File) { super::unix_handover(file) }
}

#[cfg(unix)]
fn unix_handover(file: &File) {
    use std::os::fd::AsRawFd;
    unsafe extern "C" { fn fcntl(descriptor: i32, command: i32, ...) -> i32; }
    unsafe { fcntl(file.as_raw_fd(), 2, 0) };
}

/// 📍️ The pool directory every compiler of the machine agrees on.
fn directory() -> PathBuf {
    if let Some(path) = std::env::var_os(DIRECTORY_VARIABLE).filter(|path| !path.is_empty()) { return path.into(); }
    let home = |name: &str| std::env::var_os(name).map(PathBuf::from);
    #[cfg(windows)]
    let base = home("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir).join("Semio");
    #[cfg(target_os = "macos")]
    let base = home("HOME").unwrap_or_else(std::env::temp_dir).join("Library/Caches/Semio");
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = home("XDG_CACHE_HOME").or_else(|| home("HOME").map(|path| path.join(".cache"))).unwrap_or_else(std::env::temp_dir).join("semio");
    base.join("rustc-gate")
}

fn now_nanoseconds() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos()) }

fn lock_file(path: &Path) -> Option<File> { OpenOptions::new().create(true).truncate(false).write(true).open(path).ok() }

fn try_lock(file: &File) -> bool { matches!(file.try_lock(), Ok(())) }

/// 🎫️ A place in the queue: a file whose OS lock is held for as long as the waiter lives.
struct Ticket { path: PathBuf, name: String, _file: File }

impl Ticket {
    fn take(queue: &Path) -> Option<Ticket> {
        let name = ticket_name(now_nanoseconds(), std::process::id());
        let path = queue.join(&name);
        let file = lock_file(&path)?;
        file.lock().ok()?;
        Some(Ticket { path, name, _file: file })
    }
}

impl Drop for Ticket { fn drop(&mut self) { let _ = fs::remove_file(&self.path); } }

/// 🎫️ The tickets of the queue with their liveness; a ticket whose lock is free belongs to a dead waiter and is reclaimed (unless it is younger than the grace that lets its owner lock it).
fn queue_state(queue: &Path, grace: Duration) -> Vec<(String, bool)> {
    let now = now_nanoseconds();
    let mut tickets: Vec<(String, bool)> = fs::read_dir(queue).into_iter().flatten().flatten().filter_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        let alive = match OpenOptions::new().write(true).open(entry.path()) {
            Err(_) => return None,
            Ok(file) => match file.try_lock() {
                Err(TryLockError::WouldBlock) => true,
                Err(TryLockError::Error(_)) => true,
                Ok(()) => {
                    let born: u128 = name.split('-').next().and_then(|digits| digits.parse().ok()).unwrap_or(0);
                    let young = now.saturating_sub(born) < grace.as_nanos();
                    drop(file);
                    if !young { let _ = fs::remove_file(entry.path()); }
                    young
                }
            },
        };
        Some((name, alive))
    }).collect();
    tickets.sort();
    tickets
}

/// 🎟️ The admission of one compiler: the held slot lock and the index it sits at.
#[cfg_attr(not(unix), allow(dead_code))]
struct Admission { file: File, index: u64 }

struct Pool { slots: u64, slot_directory: PathBuf, stamp: PathBuf, queue: PathBuf, floor: u64, estimate: u64, ramp: Duration, forced_memory: Option<u64> }

impl Pool {
    fn open() -> Option<Pool> {
        let root = directory();
        let (slot_directory, queue) = (root.join("slots"), root.join("queue"));
        fs::create_dir_all(&slot_directory).ok()?;
        fs::create_dir_all(&queue).ok()?;
        let cores = std::thread::available_parallelism().map_or(1, |count| count.get() as u64);
        let forced = std::env::var(SLOTS_VARIABLE).ok().and_then(|text| text.parse().ok());
        let total = platform::memory().map_or(0, |(total, _)| total);
        Some(Pool {
            slots: slot_count(cores, policy("coresPerSlot"), forced),
            stamp: root.join("stamp"),
            floor: floor_megabytes(total, policy("floorBasisPoints"), policy("floorMinimumMegabytes"), policy("floorMaximumMegabytes")),
            estimate: policy("estimateMegabytes"),
            ramp: Duration::from_millis(policy("rampMilliseconds")),
            forced_memory: std::env::var(MEMORY_VARIABLE).ok().and_then(|text| text.parse().ok()),
            slot_directory,
            queue,
        })
    }

    fn available(&self) -> Option<u64> { self.forced_memory.or_else(|| platform::memory().map(|(_, available)| available)) }

    fn ramping(&self) -> bool { fs::metadata(&self.stamp).and_then(|meta| meta.modified()).ok().and_then(|stamp| stamp.elapsed().ok()).is_some_and(|age| age < self.ramp) }

    fn stamped(&self) { if let Some(file) = lock_file(&self.stamp) { let _ = file.set_modified(SystemTime::now()); } }

    fn busy(&self) -> u64 { (0..self.slots).filter(|index| lock_file(&self.slot_directory.join(format!("slot-{index}"))).is_some_and(|file| file.try_lock().is_err())).count() as u64 }

    fn try_take(&self) -> Option<Admission> {
        for index in 0..self.slots {
            let Some(file) = lock_file(&self.slot_directory.join(format!("slot-{index}"))) else { continue };
            if !try_lock(&file) { continue; }
            if index > 0 && (self.ramping() || !memory_admits(self.available(), self.floor, self.estimate, index)) { return None; }
            if index > 0 { self.stamped(); }
            return Some(Admission { file, index });
        }
        None
    }

    fn admit(&self, report: &dyn Fn(String)) -> Admission {
        let started = Instant::now();
        let grace = Duration::from_millis(policy("ticketGraceMilliseconds"));
        if fs::read_dir(&self.queue).is_ok_and(|mut entries| entries.next().is_none()) {
            if let Some(admission) = self.try_take() { return admission; }
        }
        let ticket = loop {
            if let Some(ticket) = Ticket::take(&self.queue) { break Some(ticket); }
            std::thread::sleep(Duration::from_millis(policy("pollMinimumMilliseconds")));
            if let Some(admission) = self.try_take() { return admission; }
        };
        let (mut polls, mut reported, mut first) = (0u32, started, true);
        loop {
            let tickets = queue_state(&self.queue, grace);
            let ahead = ticket.as_ref().map_or(0, |ticket| position(&tickets, &ticket.name));
            if ahead == 0 {
                if let Some(admission) = self.try_take() { drop(ticket); return admission; }
            }
            let due = Duration::from_millis(if first { policy("firstProgressMilliseconds") } else { policy("progressMilliseconds") });
            if reported.elapsed() >= due {
                first = false;
                reported = Instant::now();
                let memory = self.available().map_or("unknown".to_string(), |free| format!("{} MB free of a {} + {} MB need", free, self.floor, self.estimate));
                report(format!("rustc-gate: queued at position {} of {}, {} of {} compiler slots busy, memory {}, waited {} s", ahead + 1, tickets.len().max(ahead + 1), self.busy(), self.slots, memory, started.elapsed().as_secs()));
            }
            std::thread::sleep(Duration::from_millis(poll_milliseconds(polls, policy("pollMinimumMilliseconds"), policy("pollMaximumMilliseconds"))));
            polls = polls.saturating_add(1);
        }
    }
}

fn real_compiler() -> PathBuf { std::env::var_os(REAL_VARIABLE).filter(|path| !path.is_empty()).map_or_else(|| PathBuf::from("rustc"), PathBuf::from) }

fn trace(started: Instant, admission: &Admission) {
    if std::env::var_os(TRACE_VARIABLE).is_some_and(|value| value == "1") { eprintln!("rustc-gate: admitted slot {} after {} us", admission.index, started.elapsed().as_micros()); }
}

#[cfg(unix)]
fn run(mut command: Command, held: Option<Admission>) -> ExitCode {
    use std::os::unix::process::CommandExt;
    if let Some(admission) = &held { platform::handover(&admission.file); }
    let failure = command.exec();
    eprintln!("rustc-gate: cannot start {}: {failure}", command.get_program().to_string_lossy());
    drop(held);
    ExitCode::from(127)
}

#[cfg(not(unix))]
fn run(mut command: Command, held: Option<Admission>) -> ExitCode {
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(failure) => { eprintln!("rustc-gate: cannot start {}: {failure}", command.get_program().to_string_lossy()); return ExitCode::from(127); }
    };
    platform::bind_lifetime(&child);
    let status = child.wait();
    drop(held);
    match status { Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8), Err(_) => ExitCode::from(1) }
}

/// 🚀️ Admits the compiler call of this process and runs the real `rustc` with the same arguments.
pub fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os().skip(1).map(|argument| argument.to_string_lossy().into_owned()).collect();
    let mut command = Command::new(real_compiler());
    command.args(std::env::args_os().skip(1));
    if passthrough(&arguments) { return run(command, None); }
    let started = Instant::now();
    let Some(pool) = Pool::open() else {
        eprintln!("rustc-gate: warning: the pool directory {} is not writable; compiling unadmitted", directory().display());
        return run(command, None);
    };
    let admission = pool.admit(&|line| eprintln!("{line}"));
    trace(started, &admission);
    run(command, Some(admission))
}
