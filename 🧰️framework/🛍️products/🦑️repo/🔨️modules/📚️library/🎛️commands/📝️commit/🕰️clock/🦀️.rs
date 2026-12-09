//! 🕰️ The local wall clock as calendar parts, from the operating system.

/// 🗓️ A local calendar moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl Moment {
    /// 🧱️ A moment from its parts.
    pub fn of(parts: &[i64]) -> Moment {
        let at = |index: usize| parts.get(index).copied().unwrap_or(0);
        Moment { year: at(0) as i32, month: at(1) as u32, day: at(2) as u32, hour: at(3) as u32, minute: at(4) as u32, second: at(5) as u32 }
    }

    /// 🕰️ The current local moment.
    pub fn now() -> Moment {
        let milliseconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as i64);
        local(milliseconds).unwrap_or_else(|| utc(milliseconds))
    }
}

fn utc(milliseconds: i64) -> Moment {
    let seconds = milliseconds.div_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    Moment { year: year as i32, month: month as u32, day: day as u32, hour: (rest / 3600) as u32, minute: (rest % 3600 / 60) as u32, second: (rest % 60) as u32 }
}

#[cfg(unix)]
fn local(milliseconds: i64) -> Option<Moment> {
    use std::ffi::{c_char, c_int, c_long};
    #[repr(C)]
    struct Tm {
        second: c_int,
        minute: c_int,
        hour: c_int,
        day: c_int,
        month: c_int,
        year: c_int,
        remaining: [c_int; 3],
        offset: c_long,
        zone: *const c_char,
    }
    unsafe extern "C" {
        fn localtime_r(seconds: *const c_long, output: *mut Tm) -> *mut Tm;
    }
    let seconds = c_long::try_from(milliseconds.div_euclid(1000)).ok()?;
    let mut time = std::mem::MaybeUninit::uninit();
    if unsafe { localtime_r(&seconds, time.as_mut_ptr()) }.is_null() {
        return None;
    }
    let time = unsafe { time.assume_init() };
    Some(Moment { year: time.year + 1900, month: (time.month + 1) as u32, day: time.day as u32, hour: time.hour as u32, minute: time.minute as u32, second: time.second as u32 })
}

#[cfg(windows)]
fn local(milliseconds: i64) -> Option<Moment> {
    use std::ffi::c_void;
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millisecond: u16,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FileTimeToSystemTime(input: *const FileTime, output: *mut SystemTime) -> i32;
        fn SystemTimeToTzSpecificLocalTime(zone: *const c_void, input: *const SystemTime, output: *mut SystemTime) -> i32;
    }
    let ticks = u64::try_from(milliseconds.checked_add(11_644_473_600_000)?).ok()?.checked_mul(10_000)?;
    let file_time = FileTime { low: ticks as u32, high: (ticks >> 32) as u32 };
    let mut utc = std::mem::MaybeUninit::uninit();
    let mut local = std::mem::MaybeUninit::uninit();
    if unsafe { FileTimeToSystemTime(&file_time, utc.as_mut_ptr()) } == 0 {
        return None;
    }
    if unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), utc.as_ptr(), local.as_mut_ptr()) } == 0 {
        return None;
    }
    let local = unsafe { local.assume_init() };
    Some(Moment { year: i32::from(local.year), month: u32::from(local.month), day: u32::from(local.day), hour: u32::from(local.hour), minute: u32::from(local.minute), second: u32::from(local.second) })
}
