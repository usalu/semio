//! 🩺️ Measurement only, never shipped: time, calls, live heap and heap peak growth per step of one run. `measure.rs` feeds `LIVE` and `PEAK` from its allocator.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

pub static LIVE: AtomicIsize = AtomicIsize::new(0);
pub static PEAK: AtomicIsize = AtomicIsize::new(0);

/// 🧮️ What one step cost over all its calls; steps nest, so an outer step contains its inner ones.
#[derive(Default, Clone, Copy)]
pub struct Step { pub calls: u64, pub nanos: u128, pub held: isize, pub grew: isize }

static STEPS: Mutex<BTreeMap<&'static str, Step>> = Mutex::new(BTreeMap::new());

pub struct Guard(&'static str, Instant, isize, isize);

/// ⏱️ Counts from here until the guard is dropped.
pub fn enter(name: &'static str) -> Guard { Guard(name, Instant::now(), LIVE.load(Ordering::Relaxed), PEAK.load(Ordering::Relaxed)) }

impl Drop for Guard {
    fn drop(&mut self) {
        let (nanos, live, peak) = (self.1.elapsed().as_nanos(), LIVE.load(Ordering::Relaxed), PEAK.load(Ordering::Relaxed));
        let Ok(mut steps) = STEPS.lock() else { return; };
        let step = steps.entry(self.0).or_default();
        step.calls += 1;
        step.nanos += nanos;
        step.held += live - self.2;
        step.grew += peak - self.3;
    }
}

/// 📋️ Prints the table so far.
pub fn print(at: &str) {
    let Ok(steps) = STEPS.lock() else { return; };
    let mib = |bytes: isize| bytes as f64 / 1_048_576.0;
    eprintln!("probe {at}: live={:.0} MiB peak={:.0} MiB", mib(LIVE.load(Ordering::Relaxed)), mib(PEAK.load(Ordering::Relaxed)));
    for (name, step) in steps.iter() { eprintln!("probe {name:<22} calls={:<8} s={:<9.2} held={:<9.1} peak+={:.1}", step.calls, step.nanos as f64 / 1e9, mib(step.held), mib(step.grew)); }
}
