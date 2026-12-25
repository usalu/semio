//! 🕵️ Clock of the trace primitives: the installable monotonic microsecond source, its exact installer and the native and browser default readers. See [`super`].

use super::*;

//#region 🕰️Clock
/// 🕰️ Host-installable monotonic-microseconds clock override, checked by [`now_us`] before falling
/// back to [`default_clock_us`]. Set at most meaningfully once, at host startup — mirrors
/// `HostAsyncRuntime::now_ms`'s "the implementation supplies the clock" seam, just via a free fn
/// instead of a trait method (this crate has no runtime/host object to hang a trait on).
static CLOCK_OVERRIDE: OnceLock<fn() -> Option<u64>> = OnceLock::new();

/// ⏰️ Installs one real monotonic-microseconds source shared by deadlines and watchdogs.
pub fn install_clock(clock: fn() -> Option<u64>) -> Result<(), fn() -> Option<u64>> {
    install_exact_clock(&CLOCK_OVERRIDE, clock)
}

pub(super) fn install_exact_clock(authority: &OnceLock<fn() -> Option<u64>>, clock: fn() -> Option<u64>) -> Result<(), fn() -> Option<u64>> {
    let existing = authority.get_or_init(|| clock);
    if std::ptr::fn_addr_eq(*existing, clock) {
        Ok(())
    } else {
        Err(clock)
    }
}

/// 🌐️ Converts fractional platform milliseconds into checked unsigned microseconds.
pub fn microseconds_from_milliseconds(milliseconds: f64) -> Option<u64> {
    let microseconds = milliseconds * 1_000.0;
    ((0.0..18_446_744_073_709_551_616.0).contains(&microseconds)).then(|| microseconds.floor() as u64)
}

/// 😴️ The most one interval between two readings of the awake clock counts, so a suspended, stopped or swapped-out process spends no more of any wait than this.
pub const AWAKE_CREDIT_US: u64 = 2_000_000;

/// 😴️ The pure rule of the awake clock: monotonic time less everything one interval between two readings exceeded [`AWAKE_CREDIT_US`]. Cases: `🧫️fixtures/⏸️pauses`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AwakeLedger {
    last_us: u64,
    lost_us: u64,
}

impl AwakeLedger {
    /// 👁️ Reads the awake clock at monotonic `now_us`.
    pub fn observe(&mut self, now_us: u64) -> u64 {
        self.lost_us = self.lost_us.saturating_add(now_us.saturating_sub(self.last_us).saturating_sub(AWAKE_CREDIT_US));
        self.last_us = self.last_us.max(now_us);
        self.last_us - self.lost_us
    }
}

/// ⏰️ The native process's awake instant, the clock of every host deadline. A ticker reads it four times a second, so only a pause of the whole process leaves an interval to cut.
#[cfg(not(target_arch = "wasm32"))]
pub fn awake_instant() -> std::time::Instant {
    static STATE: OnceLock<(std::time::Instant, std::sync::Mutex<AwakeLedger>)> = OnceLock::new();
    let read = |(origin, ledger): &(std::time::Instant, std::sync::Mutex<AwakeLedger>)| {
        let mut ledger = ledger.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *origin + std::time::Duration::from_micros(ledger.observe(u64::try_from(origin.elapsed().as_micros()).unwrap_or(u64::MAX)))
    };
    let state = STATE.get_or_init(|| {
        std::thread::Builder::new()
            .name("semio-awake-clock".into())
            .spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_millis(250));
                awake_instant();
            })
            .expect("the awake clock ticker starts");
        (std::time::Instant::now(), std::sync::Mutex::new(AwakeLedger::default()))
    });
    read(state)
}

/// ⏰️ A Wasm build has no ticker: its embedding host owns the pauses.
#[cfg(target_arch = "wasm32")]
pub fn awake_instant() -> std::time::Instant {
    std::time::Instant::now()
}

/// 🕐️ The native process clock: awake microseconds since its first reading.
#[cfg(not(target_arch = "wasm32"))]
#[inline(never)]
pub(super) fn default_clock_us() -> Option<u64> {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    u64::try_from(awake_instant().saturating_duration_since(*START.get_or_init(awake_instant)).as_micros()).ok()
}

/// 🕐️ Native and WASI p2 clocks preserve their actual monotonic microsecond precision.
#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
#[inline(never)]
pub(super) fn default_clock_us() -> Option<u64> {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    u64::try_from(START.get_or_init(std::time::Instant::now).elapsed().as_micros()).ok()
}

/// 🔒️ Bare Wasm must install its embedding host's real clock before instrumentation or work.
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
#[inline(never)]
pub(super) fn default_clock_us() -> Option<u64> {
    None
}

/// 📖️ Current monotonic microsecond reading: the host's [`install_clock`] override if one was set,
/// else [`default_clock_us`] for this target.
#[inline(never)]
pub fn try_now_us() -> Option<u64> {
    match CLOCK_OVERRIDE.get() {
        Some(clock) => clock(),
        None => default_clock_us(),
    }
}

/// ⏱️ Instrumentation requires the same installed real clock as interactive deadlines.
pub fn now_us() -> u64 {
    try_now_us().expect("real monotonic microsecond clock must be installed before instrumentation")
}
//#endregion 🕰️Clock

#[cfg(test)]
mod awake_clock_laws {
    use super::*;

    /// ⏸️ LAW (cases `⏸️pauses`): one pause of the process spends at most the credit of a host deadline, and the deadline still passes after that much awake time.
    #[test]
    fn no_single_pause_spends_a_host_deadline() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏸️pauses/🔣️.json")).expect("pause cases");
        let number = |value: &serde_json::Value| value.as_u64().expect("number");
        let (credit, tick, deadline) = (number(&cases["hostCreditUs"]), number(&cases["hostTickUs"]), number(&cases["hostDeadlineUs"]));
        assert_eq!(AWAKE_CREDIT_US, credit);
        for case in cases["pauses"].as_array().expect("pauses") {
            let pause = number(&case["pauseUs"]);
            let (mut ledger, mut now) = (AwakeLedger::default(), 0);
            for _ in 0..40 {
                now += tick;
                assert_eq!(ledger.observe(now), now, "{case}: an unpaused clock is the monotonic clock");
            }
            let before = ledger.observe(now);
            now += pause;
            let after = ledger.observe(now);
            assert_eq!(after - before, pause.min(credit), "{case}");
            assert!(after < deadline, "{case}: the pause spent the deadline");
            let mut awake = after;
            while awake < deadline {
                now += tick;
                awake = ledger.observe(now);
            }
            assert_eq!(awake - after, (deadline - after).div_ceil(tick) * tick, "{case}: a standstill is found after the awake remainder");
        }
    }
}
