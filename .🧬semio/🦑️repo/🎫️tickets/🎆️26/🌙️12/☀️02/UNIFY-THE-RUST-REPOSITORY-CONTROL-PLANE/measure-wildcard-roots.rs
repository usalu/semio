//! 📦 Measures allocations while consuming an early match and an entire installation directory.
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

mod roots { include!(env!("ROOTS_SOURCE")); }

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        BYTES.fetch_add(size, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[global_allocator]
static ALLOC: Counter = Counter;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let root = Path::new(&args[1]);
    let count = args[3].parse::<usize>().unwrap();
    let before = BYTES.load(Ordering::Relaxed);
    let mut last = None;
    for item in roots::package_roots(root, [args[2].as_str()]).take(count) {
        last = Some(std::hint::black_box(item));
    }
    let used = BYTES.load(Ordering::Relaxed) - before;
    println!("{} {}", used, last.unwrap().strip_prefix(root).unwrap().display());
}
