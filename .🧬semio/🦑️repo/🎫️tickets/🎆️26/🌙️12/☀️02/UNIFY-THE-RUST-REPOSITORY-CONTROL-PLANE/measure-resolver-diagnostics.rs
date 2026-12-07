//! 📦 Measures allocations while consuming an early match and an entire installation directory.
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use semio_framework_tool_registry::{authored, resolve::{Host, Resolver}};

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
    let registry = authored();
    let entry = registry["tools"].as_array().unwrap().iter().find(|tool| tool["id"] == "nx").unwrap();
    let host = Host::current(None, &|_| None);
    let resolver = Resolver::new(root, registry, host, |root, name, _| root.join(name));
    let before = BYTES.load(Ordering::Relaxed);
    let (result, trace) = if args[2] == "inspect" {
        resolver.inspect(entry, None)
    } else {
        (resolver.command(entry, None), Vec::new())
    };
    let used = BYTES.load(Ordering::Relaxed) - before;
    assert!(result.command.is_none());
    println!("{} {}", used, trace.len());
}
