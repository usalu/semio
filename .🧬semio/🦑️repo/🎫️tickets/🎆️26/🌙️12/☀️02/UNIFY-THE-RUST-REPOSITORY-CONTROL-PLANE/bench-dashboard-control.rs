//! 🧮 Compare the old two-buffer encoding and direct framing for the same JSON.

use semio_framework_repo_dashboard_wire::ipc;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Counted;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn change(bytes: isize) {
    if ACTIVE.load(Relaxed) {
        let live = LIVE.fetch_add(bytes, Relaxed) + bytes;
        PEAK.fetch_max(live.max(0) as usize, Relaxed);
    }
}

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let bytes = unsafe { System.alloc(layout) };
        if !bytes.is_null() { change(layout.size() as isize); }
        bytes
    }
    unsafe fn realloc(&self, bytes: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let updated = unsafe { System.realloc(bytes, layout, size) };
        if !updated.is_null() { change(size as isize - layout.size() as isize); }
        updated
    }
    unsafe fn dealloc(&self, bytes: *mut u8, layout: Layout) {
        change(-(layout.size() as isize));
        unsafe { System.dealloc(bytes, layout); }
    }
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;

fn baseline(message: &serde_json::Value) -> Vec<u8> {
    ipc::frame(ipc::KIND_CONTROL, &serde_json::to_vec(message).unwrap()).unwrap()
}

fn direct(message: &serde_json::Value) -> Vec<u8> {
    ipc::control_frame(message).unwrap()
}

fn peak(action: fn(&serde_json::Value) -> Vec<u8>, message: &serde_json::Value) -> usize {
    LIVE.store(0, Relaxed);
    PEAK.store(0, Relaxed);
    ACTIVE.store(true, Relaxed);
    drop(std::hint::black_box(action(message)));
    ACTIVE.store(false, Relaxed);
    assert_eq!(LIVE.load(Relaxed), 0);
    PEAK.load(Relaxed)
}

fn main() {
    let source = std::env::args_os().nth(1).expect("retained frame fixture");
    let message: serde_json::Value = serde_json::from_slice(&std::fs::read(source).unwrap()).unwrap();
    let expected = baseline(&message);
    let framed = direct(&message);
    assert_eq!(expected, framed);
    let before = peak(baseline, &message);
    let after = peak(direct, &message);
    assert!(after < before, "the encoder must keep only one frame buffer: {before} / {after}");
    let mut timings = [Vec::new(), Vec::new()];
    let encoders = [baseline as fn(&serde_json::Value) -> Vec<u8>, direct];
    for turn in 0..40 {
        for index in [turn % 2, (turn + 1) % 2] {
            let at = Instant::now();
            let frame = encoders[index](&message);
            timings[index].push(at.elapsed().as_micros());
            std::hint::black_box(frame);
        }
    }
    for values in &mut timings { values.sort_unstable(); }
    println!("{}", serde_json::json!({"frameBytes": expected.len(), "baselinePeakBytes": before, "directPeakBytes": after,
        "baselineCapacityBytes": expected.capacity(), "directCapacityBytes": framed.capacity(),
        "baselineMedianMicroseconds": timings[0][20], "directMedianMicroseconds": timings[1][20], "pairs": 40}));
}
