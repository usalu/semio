use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting;
static FREED: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { unsafe { System.alloc(layout) } }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { FREED.fetch_add(layout.size(), Ordering::Relaxed); unsafe { System.dealloc(ptr, layout) } }
}
#[global_allocator] static ALLOCATOR: Counting = Counting;
fn main() {
    for count in [0usize, 1, 1000] {
        let mut map: BTreeMap<usize, [f64; 3]> = (0..count).map(|i| (i, [i as f64, 0.0, 0.0])).collect();
        let before = FREED.load(Ordering::Relaxed);
        let mut removed = 0;
        while map.pop_first().is_some() { removed += 1; }
        let during = FREED.load(Ordering::Relaxed) - before;
        drop(map);
        let released = FREED.load(Ordering::Relaxed) - before;
        assert_eq!(removed, count);
        assert_eq!(released == 0, count == 0);
        println!("entries={count} node_bytes_during_pop={during} node_bytes_total={released} current_node_quote=0");
    }
}
