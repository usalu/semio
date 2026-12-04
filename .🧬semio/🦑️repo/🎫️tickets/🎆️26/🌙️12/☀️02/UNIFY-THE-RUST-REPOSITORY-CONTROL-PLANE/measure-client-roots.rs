//! 📍️ Counts allocations for a complete negotiated client workspace session.
use semio_framework_repo_mcp::{serve_client_workspace, Profile, RecordingRepository};
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: Counter = Counter;
unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { System.dealloc(ptr, layout) }
}

fn main() {
    serve_client_workspace(Profile::Generic, |_| RecordingRepository::new(), |uris| {
        uris.into_iter().next().map(PathBuf::from).ok_or_else(|| "missing fixture root".into())
    }).unwrap();
    eprintln!("{} {}", CALLS.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
}
