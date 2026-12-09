//! 🪜️ Adaptive monotonic clock sampling for bounded interactive turns.

//#region 🪜️ClockStride
/// 🪜️ A step's clock, read for real only every `stride` calls. A job that checks its deadline after
/// every unit of work used to read the host clock just as often; inside a Wasm guest that read is a
/// component-model host call, and measured 2026-09-24 (ticket 26/09/23 slice G6) the `🀄️wfc` genesis
/// solve made 6.7 million of them in one `inference_run`. The stride is recalibrated at every real
/// read so reads land about [`ClockStride::TARGET_READ_INTERVAL_US`] apart, which is also the most a
/// deadline is overshot by. Every [`StepContext`] a driver builds carries one: the step begins at the
/// driver's own entry reading ([`ClockStride::begin`]), so a new step costs no read of its own, and the
/// calibrated stride carries from step to step. Law: `🧫️fixtures/🪜️clock-stride-law.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockStride {
    stride: u32,
    remaining: u32,
    last_read_us: Option<u64>,
}

impl ClockStride {
    /// 🪜️ The ONE bound of the stride: a real read lands about this many µs of work apart, and a deadline is overshot by at most this much (plus one unit). It was 64 µs, which in the browser guest is one jco async task per 64 µs of work: `operationClockUs` measured 14.4% inclusive of a 20 s guest turn (`📓️guest-turns-2026-11-25.md`).
    pub const TARGET_READ_INTERVAL_US: u64 = 512;
    /// 🧮️ The most calls (and, through [`ClockStride::note_work`], declared work units) a calibrated stride may answer from its last reading.
    pub const MAXIMUM_STRIDE: u32 = 4_096;

    pub const fn new() -> Self {
        Self { stride: 1, remaining: 0, last_read_us: None }
    }

    /// 🏁️ Begins a step at `start_us`, the reading its driver made at entry: the step's first
    /// `stride - 1` reads answer it, and the calibrated stride is kept.
    pub fn begin(&mut self, start_us: Option<u64>) {
        if start_us.is_none() || matches!((start_us,self.last_read_us),(Some(now),Some(last)) if now<last) {
            self.remaining=0;
            return;
        }
        self.last_read_us = start_us;
        self.remaining = if start_us.is_some() { self.stride - 1 } else { 0 };
    }

    /// ⏱️ The clock as of the last real read of `clock`, which is at most one stride of calls old.
    pub fn read(&mut self, clock: fn() -> Option<u64>) -> Option<u64> {
        if self.remaining > 0 {
            self.remaining -= 1;
            return self.last_read_us;
        }
        let now = clock()?;
        if let Some(last) = self.last_read_us {
            if now<last {self.last_read_us=Some(now);self.remaining=0;return None;}
            let elapsed = (now-last).max(1);
            let calibrated = u64::from(self.stride) * Self::TARGET_READ_INTERVAL_US / elapsed;
            self.stride = calibrated.clamp(1, u64::from(Self::MAXIMUM_STRIDE).min(u64::from(self.stride) * 2)) as u32;
        }
        self.last_read_us = Some(now);
        self.remaining = self.stride - 1;
        Some(now)
    }

    /// ⚖️ Charges a unit that DECLARES `units` of work against the stride: it answers `units` calls from the last reading, not one, so a unit dearer than the calibration (a stride grown on cheap units meeting an expensive one) forces the next call to read the real clock instead of overshooting by `stride x unit cost`. Never reads the clock itself.
    pub fn note_work(&mut self, units: u64) {
        let extra = units.saturating_sub(1).min(u64::from(self.remaining));
        self.remaining -= extra as u32;
    }

    /// 🧬️ A copy that keeps the calibrated stride and owes its first answer a real reading: the clock a detached work loan reads, so a loan created for one effect costs one import per stride of units instead of one per unit.
    pub fn recalibrating(&self) -> Self {
        Self { remaining: 0, ..*self }
    }

    /// 🪆️ A copy for a work loan nested inside a live step: it keeps the step's calibrated stride AND its remaining answers, so a loan that lasts one unit owes no host clock call of its own while the step's reading is fresh. A loan born from [`ClockStride::recalibrating`] reads for real at its first check, which cost one host clock call per unit for every unit that opens its own loan (heap-sort triplet, assembly and mesh units: 33 108 reads for the 4 839 units of the Demo solve). The nested copy's own answers are not written back, so the step's calls alone drain the shared reading and the deadline is overshot by at most one stride of the step's own calls, as for a step without loans.
    pub fn nested(&self) -> Self {
        *self
    }

    /// ⏳️ Whether the strided reading is still before `deadline_us`; a missing clock is never before it.
    pub fn before_deadline(&mut self, clock: fn() -> Option<u64>, deadline_us: u64) -> bool {
        self.read(clock).is_some_and(|now| now < deadline_us)
    }

    /// 🕰️ The last reading, without reading the clock.
    pub fn latest_us(&self) -> Option<u64> {
        self.last_read_us
    }

    /// 📖️ How many calls the next real read is apart — the law's observable.
    pub fn stride(&self) -> u32 {
        self.stride
    }
}

impl Default for ClockStride {
    fn default() -> Self {
        Self::new()
    }
}
//#endregion 🪜️ClockStride

//#region 🪜️InstantDeadline
/// 🧭️ The process's monotonic microsecond clock, anchored at its first reading: the clock a [`std::time::Instant`] deadline is compared on, so converting the deadline costs no clock read.
fn process_clock_us() -> Option<u64> {
    u64::try_from(process_epoch().elapsed().as_micros()).ok()
}

fn process_epoch() -> std::time::Instant {
    static EPOCH: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    *EPOCH.get_or_init(std::time::Instant::now)
}

/// 🪜️ A [`std::time::Instant`] deadline answered through a [`ClockStride`]: a loop that asked `Instant::now() >= deadline` once per unit made one WASI `monotonic-clock#now` host call per unit inside a Wasm guest (a jco async task each, 28% of a shard worker during a 1 550 page PDF open, ticket 26/11/22 `📓️guest-clock-reads.md`). The gate reads for real about every [`ClockStride::TARGET_READ_INTERVAL_US`] of work, which is also the most the deadline is overshot by (plus one unit). A gate always owes its first answer a real reading, so a stride calibrated by an earlier turn never answers from a previous turn.
#[derive(Clone, Copy, Debug)]
pub struct InstantDeadline {
    stride: ClockStride,
    deadline_us: u64,
    clock: fn() -> Option<u64>,
}

impl InstantDeadline {
    /// ⏳️ A gate for `deadline` that keeps the calibration of `stride`.
    pub fn new(deadline: std::time::Instant, stride: ClockStride) -> Self {
        let deadline_us = u64::try_from(deadline.saturating_duration_since(process_epoch()).as_micros()).unwrap_or(u64::MAX);
        Self::with_clock(deadline_us, stride, process_clock_us)
    }

    /// 🧪️ A gate over an explicit microsecond clock, for laws that count its reads.
    pub fn with_clock(deadline_us: u64, stride: ClockStride, clock: fn() -> Option<u64>) -> Self {
        Self { stride: stride.recalibrating(), deadline_us, clock }
    }

    /// 🛑️ Whether the strided reading has reached the deadline; a missing clock has.
    pub fn reached(&mut self) -> bool {
        !self.stride.before_deadline(self.clock, self.deadline_us)
    }

    /// 🧬️ The calibration to hand to the next gate.
    pub fn stride(&self) -> ClockStride {
        self.stride
    }
}
//#endregion 🪜️InstantDeadline
