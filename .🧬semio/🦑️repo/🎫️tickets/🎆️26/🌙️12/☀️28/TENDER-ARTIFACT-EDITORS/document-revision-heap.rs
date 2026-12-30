//! 🧪️ Observes heap activity of the actual bounded document revision source.
#![allow(dead_code)]
#[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📃️document/revision.rs"]
mod revision;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
thread_local! { static OBSERVE: Cell<Option<(usize, usize)>> = const { Cell::new(None) }; }
struct Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() { let _ = OBSERVE.try_with(|v| { if let Some((n, bytes)) = v.get() { v.set(Some((n + 1, bytes + layout.size()))); } }); }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) { unsafe { System.dealloc(pointer, layout) } }
}
#[global_allocator] static ALLOCATOR: Count = Count;
fn observed<T>(run: impl FnOnce() -> T) -> (T, (usize, usize)) {
    OBSERVE.with(|v| v.set(Some((0, 0)))); let result = run();
    let receipt = OBSERVE.with(|v| v.replace(None).unwrap()); (result, receipt)
}
#[test]
fn revision_only_allocates_the_final_ascii_string() {
    let text = "🧪x".repeat(16_384);
    let (bytes, heap) = observed(|| {
        let mut cursor = revision::DocumentRevisionCursor::new(&text);
        while !cursor.is_complete() { cursor.advance(&text, 257).unwrap(); }
        cursor.finish(&text).unwrap()
    });
    assert_eq!(heap, (0, 0));
    let (rendered, heap) = observed(|| String::from_utf8(bytes.to_vec()).unwrap());
    assert_eq!(heap, (1, 16)); assert_eq!(rendered.len(), 16);
}
