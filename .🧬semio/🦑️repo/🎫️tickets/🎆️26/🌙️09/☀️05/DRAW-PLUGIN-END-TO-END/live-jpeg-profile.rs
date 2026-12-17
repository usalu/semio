use jpeg::{JpegDecodeInput, JpegDecodeJob};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, paged::PagedBytes, retirement::{RetireOwned, controlled::ControlledRetirement}};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[path = "effect.rs"] mod effect;

struct Meter;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
fn add(size: usize) {
    PEAK.fetch_max(LIVE.fetch_add(size, Relaxed) + size, Relaxed);
}
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() { add(layout.size()); }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(pointer, layout) };
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let next = unsafe { System.realloc(pointer, layout, size) };
        if !next.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            add(size);
        }
        next
    }
}
#[global_allocator] static ALLOCATOR: Meter = Meter;

fn retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>) {
    let budget = 1 << 20;
    while !owner.terminal_is_empty() {
        let demand = owner.next_demand(budget).unwrap();
        assert!(demand.release_bytes <= budget);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(budget),
            maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: budget, maximum_depth: demand.depth };
        effect::with_effect(grant, budget as u64, &mut None, |effect| { let _ = owner.step(budget, effect); });
    }
}
fn main() {
    type Source = PagedBytes<8388608>;
    let args: Vec<_> = std::env::args_os().collect();
    let source = {
        let bytes = std::fs::read(&args[1]).unwrap();
        assert_eq!(bytes.len(), 7_370_728);
        Source::try_from_slice(&bytes).unwrap()
    };
    PEAK.store(LIVE.load(Relaxed), Relaxed);
    let initial = LIVE.load(Relaxed);
    let job = JpegDecodeJob::<Source, PagedRaster>::new_with_output(JpegDecodeInput {
        data: source, max_pixels: 16777216, max_bytes: 8388608, max_segments: 65536, max_working_bytes: 536870912,
    }).unwrap_or_else(|_| panic!("fixture could not start"));
    let mut owner = ControlledRetirement::new(job).unwrap_or_else(|_| panic!("job owner refused"));
    let time = std::time::Instant::now();
    let mut previous = "";
    let mut totals = RetainedCloneProgress::default();
    let mut steps = 0;
    while !owner.original().unwrap().progress().done && steps < 20_000_000 {
        let job = owner.original_mut().unwrap();
        let phase = job.progress().phase;
        if previous != phase && (phase != "markers" || steps > 100) {
            println!("phase {phase} cap={} memory={} peak={} steps={steps} elapsed={:?}", totals.retained_capacity_bytes,
                LIVE.load(Relaxed), PEAK.load(Relaxed), time.elapsed());
            previous = phase;
        }
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: job.next_copy_byte_demand().max(4096),
            maximum_capacity_bytes: job.next_capacity_byte_demand(), maximum_release_bytes: 1 << 20,
            maximum_depth: job.next_depth_demand().max(1) };
        let (after, progress) = effect::with_effect(grant, 1 << 20, &mut None, |effect| job.advance(effect)).unwrap();
        assert!(progress.fits(grant));
        assert!(progress != RetainedCloneProgress::default() || after.phase != phase);
        totals = totals.checked_add(progress).unwrap();
        steps += 1;
    }
    let job = owner.original().unwrap();
    assert!(job.progress().done);
    let decode_peak = PEAK.load(Relaxed);
    let expected = std::fs::read(&args[2]).unwrap();
    let image = job.result().unwrap();
    assert_eq!((image.width, image.height, image.samples.len()), (1600, 1600, 2_560_000));
    let delta = image.samples.iter().flat_map(|sample| sample.iter().copied())
        .zip(expected).map(|(actual, oracle)| actual.abs_diff(oracle)).max().unwrap();
    assert!(delta <= 3);
    retire(&mut owner);
    println!("decode completed: steps={steps}, copied_items={}, retained_capacity={}, initial={initial}, decode_peak={decode_peak}, remaining={}, max_Sharp_delta={delta}, elapsed={:?}",
        totals.copied_items, totals.retained_capacity_bytes, LIVE.load(Relaxed), time.elapsed());
}
