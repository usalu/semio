use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize,Ordering};
static FAIL_SIZE:AtomicUsize=AtomicUsize::new(0);
static SEEN_SIZE:AtomicUsize=AtomicUsize::new(0);
struct TestAllocator;
unsafe impl GlobalAlloc for TestAllocator {
 unsafe fn alloc(&self, layout:Layout)->*mut u8 {if FAIL_SIZE.compare_exchange(layout.size(),0,Ordering::SeqCst,Ordering::SeqCst).is_ok(){return std::ptr::null_mut()} let raw=unsafe{System.alloc(layout)};SEEN_SIZE.store(layout.size(),Ordering::SeqCst);raw}
 unsafe fn dealloc(&self,ptr:*mut u8,layout:Layout){unsafe{System.dealloc(ptr,layout)}}
}
#[global_allocator] static ALLOCATOR:TestAllocator=TestAllocator;
