#[path = "/home/deck/semio/🧰️framework/🔨️modules/🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs"]
mod stride;
use std::sync::atomic::{AtomicUsize, Ordering};
use stride::ClockStride;

static INDEX: AtomicUsize = AtomicUsize::new(0);
const SAMPLES: [u64; 8] = [1001, 1002, 1102, 1103, 1500, 2000, 2100, 2300];

fn recorded() -> Option<u64> { Some(SAMPLES[INDEX.fetch_add(1, Ordering::Relaxed).min(SAMPLES.len() - 1)]) }
fn synthetic() -> Option<u64> { Some(if INDEX.fetch_add(1, Ordering::Relaxed) < 4 { 0 } else { u64::MAX }) }
fn zero() -> Option<u64> { Some(0) }

fn trace(clock: fn() -> Option<u64>, start: u64) -> Vec<(Option<u64>, u32)> {
    INDEX.store(0, Ordering::Relaxed);
    let mut stride = ClockStride::new();
    stride.begin(Some(start));
    (0..64).map(|_| { let now = stride.read(clock); (now, stride.stride()) }).collect()
}

fn main() {
    let original = trace(recorded, 1000);
    assert_eq!(trace(recorded, 1000), original);
    assert_ne!(trace(synthetic, 0), original);
    let mut clock = ClockStride::new();
    clock.begin(Some(u64::MAX));
    clock.begin(Some(0));
    assert_eq!(clock.read(zero), None);
    println!("exact readings replay the real stride; zero/MAX replay changes calibration and regresses next turn");
}
