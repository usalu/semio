//! 🕒️ Local wall-clock hours and minutes on the host running the landing gate.

#[cfg(unix)]
pub(super) fn clock(milliseconds: i64) -> Option<(u8, u8)> {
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
    Some((u8::try_from(time.hour).ok()?, u8::try_from(time.minute).ok()?))
}

#[cfg(windows)]
pub(super) fn clock(milliseconds: i64) -> Option<(u8, u8)> {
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
    Some((u8::try_from(local.hour).ok()?, u8::try_from(local.minute).ok()?))
}
