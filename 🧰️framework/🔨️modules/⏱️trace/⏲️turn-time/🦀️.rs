//! ⏲️ Per-turn wall and thread-CPU time for budget laws: wall time also counts preemption by other processes, thread CPU time does not, so a law reads both and names the turns that are slow by either measure. Native only; a target without a thread CPU clock reports `None`. See [`super`].

use std::time::{Duration, Instant};

#[cfg(all(unix, target_pointer_width = "64", any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios")))]
mod native {
    use std::time::Duration;

    #[repr(C)]
    struct Timespec {
        seconds: i64,
        nanoseconds: i64,
    }

    unsafe extern "C" {
        fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    const THREAD_CPU_CLOCK: i32 = 3;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    const THREAD_CPU_CLOCK: i32 = 16;

    pub fn thread_cpu_time() -> Option<Duration> {
        let mut time = Timespec { seconds: 0, nanoseconds: 0 };
        let status = unsafe { clock_gettime(THREAD_CPU_CLOCK, &mut time) };
        (status == 0).then(|| Duration::new(time.seconds as u64, time.nanoseconds as u32))
    }
}

#[cfg(windows)]
mod native {
    use std::time::Duration;

    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn GetThreadTimes(thread: isize, creation: *mut FileTime, exit: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
    }

    fn hundred_nanoseconds(time: &FileTime) -> u64 {
        (u64::from(time.high) << 32) | u64::from(time.low)
    }

    pub fn thread_cpu_time() -> Option<Duration> {
        let (mut creation, mut exit, mut kernel, mut user) = (FileTime::default(), FileTime::default(), FileTime::default(), FileTime::default());
        let status = unsafe { GetThreadTimes(GetCurrentThread(), &mut creation, &mut exit, &mut kernel, &mut user) };
        (status != 0).then(|| Duration::from_nanos((hundred_nanoseconds(&kernel) + hundred_nanoseconds(&user)) * 100))
    }
}

#[cfg(not(any(windows, all(unix, target_pointer_width = "64", any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios")))))]
mod native {
    use std::time::Duration;

    pub fn thread_cpu_time() -> Option<Duration> {
        None
    }
}

/// 🧵️ CPU time the calling thread has consumed so far, or `None` where the platform has no per-thread CPU clock.
pub fn thread_cpu_time() -> Option<Duration> {
    native::thread_cpu_time()
}

/// ⏲️ Wall and thread-CPU duration of one measured turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnTime {
    pub wall: Duration,
    pub cpu: Option<Duration>,
}

/// ⏱️ Started measurement of one turn on the calling thread; stop it on the same thread.
#[derive(Clone, Copy, Debug)]
pub struct TurnStopwatch {
    wall: Instant,
    cpu: Option<Duration>,
}

impl TurnStopwatch {
    /// ▶️ Starts measuring wall and thread-CPU time now.
    pub fn start() -> Self {
        Self { wall: Instant::now(), cpu: thread_cpu_time() }
    }

    /// ⏹️ Wall and thread-CPU time spent since [`TurnStopwatch::start`].
    pub fn stop(&self) -> TurnTime {
        TurnTime { wall: self.wall.elapsed(), cpu: self.cpu.zip(thread_cpu_time()).map(|(before, after)| after.saturating_sub(before)) }
    }
}

/// 🐌️ Indices of the `count` slowest turns by wall time (`by_cpu` false) or by thread-CPU time (`by_cpu` true), slowest first, each with its measured duration.
pub fn slowest_turns(times: &[TurnTime], count: usize, by_cpu: bool) -> Vec<(usize, Duration)> {
    let measure = |time: &TurnTime| if by_cpu { time.cpu.unwrap_or_default() } else { time.wall };
    let mut ranked: Vec<(usize, Duration)> = times.iter().enumerate().map(|(index, time)| (index, measure(time))).collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    ranked.truncate(count);
    ranked
}

/// 🧾️ One line naming the five slowest turns by wall time and by thread-CPU time, each as `index wall/cpu`, for assertion messages and diagnostics.
pub fn slowest_turns_report(times: &[TurnTime]) -> String {
    let describe = |by_cpu: bool| {
        slowest_turns(times, 5, by_cpu)
            .into_iter()
            .map(|(index, _)| format!("#{index} wall {:?} cpu {}", times[index].wall, times[index].cpu.map_or_else(|| "n/a".to_owned(), |cpu| format!("{cpu:?}"))))
            .collect::<Vec<_>>()
            .join("; ")
    };
    format!("slowest five by wall [{}], slowest five by cpu [{}]", describe(false), describe(true))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
