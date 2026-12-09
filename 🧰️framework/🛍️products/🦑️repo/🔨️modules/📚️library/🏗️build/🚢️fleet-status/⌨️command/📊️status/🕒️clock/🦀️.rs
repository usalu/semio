//! 🕒️ Local wall-clock time `HH:MM:SS` of an instant on the host running the command.

#[cfg(unix)]
fn local(milliseconds: i64) -> Option<(i64, i64, i64)> {
    use std::ffi::{c_char, c_int, c_long};
    #[repr(C)]
    struct Tm {
        second: c_int, minute: c_int, hour: c_int,
        remaining: [c_int; 6], offset: c_long, zone: *const c_char,
    }
    unsafe extern "C" { fn localtime_r(seconds: *const c_long, output: *mut Tm) -> *mut Tm; }
    let seconds = c_long::try_from(milliseconds.div_euclid(1000)).ok()?;
    let mut time = std::mem::MaybeUninit::uninit();
    if unsafe { localtime_r(&seconds, time.as_mut_ptr()) }.is_null() { return None; }
    let time = unsafe { time.assume_init() };
    Some((i64::from(time.hour), i64::from(time.minute), i64::from(time.second)))
}

#[cfg(windows)]
fn local(milliseconds: i64) -> Option<(i64, i64, i64)> {
    use std::ffi::c_void;
    #[repr(C)]
    struct FileTime { low: u32, high: u32 }
    #[repr(C)]
    struct SystemTime { year: u16, month: u16, day_of_week: u16, day: u16, hour: u16, minute: u16, second: u16, millisecond: u16 }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FileTimeToSystemTime(input: *const FileTime, output: *mut SystemTime) -> i32;
        fn SystemTimeToTzSpecificLocalTime(zone: *const c_void, input: *const SystemTime, output: *mut SystemTime) -> i32;
    }
    let ticks = u64::try_from(milliseconds.checked_add(11_644_473_600_000)?).ok()?.checked_mul(10_000)?;
    let file_time = FileTime { low: ticks as u32, high: (ticks >> 32) as u32 };
    let mut utc = std::mem::MaybeUninit::uninit();
    let mut local = std::mem::MaybeUninit::uninit();
    if unsafe { FileTimeToSystemTime(&file_time, utc.as_mut_ptr()) } == 0 { return None; }
    if unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), utc.as_ptr(), local.as_mut_ptr()) } == 0 { return None; }
    let local = unsafe { local.assume_init() };
    Some((i64::from(local.hour), i64::from(local.minute), i64::from(local.second)))
}

#[cfg(not(any(unix, windows)))]
fn local(milliseconds: i64) -> Option<(i64, i64, i64)> {
    let seconds = milliseconds.div_euclid(1000).rem_euclid(86_400);
    Some((seconds / 3600, seconds % 3600 / 60, seconds % 60))
}

/// 🕒️ `HH:MM:SS` of the instant in local time, the way the TypeScript twin writes it.
pub fn clock(milliseconds: f64) -> String {
    let (hour, minute, second) = local(milliseconds as i64).unwrap_or((0, 0, 0));
    format!("{hour:02}:{minute:02}:{second:02}")
}
