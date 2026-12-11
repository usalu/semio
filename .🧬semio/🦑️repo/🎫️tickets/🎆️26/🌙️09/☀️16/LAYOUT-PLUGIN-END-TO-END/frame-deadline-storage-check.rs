//! 🔬 Measures the actual shared frame scheduler with a live future deadline.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[allow(dead_code)]
#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖌️render/⏱️schedule/🦀️.rs"]
mod schedule;

use schedule::{FrameScheduler, InvalidationReason};

struct AllocationCounter;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for AllocationCounter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: AllocationCounter = AllocationCounter;

fn main() {
    let measured_turns = 100_000;
    let mut scheduler = FrameScheduler::new();
    scheduler.request_deadline(10.0, InvalidationReason::PAINT);
    let initial = ALLOCATIONS.load(Ordering::Relaxed);
    let began = Instant::now();
    for _ in 0..measured_turns {
        assert_eq!(std::hint::black_box(&mut scheduler).should_render(1.0), None);
    }
    let elapsed = began.elapsed();
    let allocations = ALLOCATIONS.load(Ordering::Relaxed) - initial;
    assert_eq!(allocations, 0);
    assert_eq!(scheduler.should_render(10.0), Some(InvalidationReason::PAINT));
    assert_eq!(scheduler.should_render(10.0), None);
    println!("{} actual deadline checks, {} allocations, {:?}", measured_turns, allocations, elapsed);
}
