use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
static FAIL:AtomicBool=AtomicBool::new(false);
static SIZE:AtomicUsize=AtomicUsize::new(0);
struct TestAllocator;
unsafe impl GlobalAlloc for TestAllocator {
 unsafe fn alloc(&self, layout:Layout)->*mut u8 { if layout.size()==4 && FAIL.swap(false,Ordering::SeqCst){return std::ptr::null_mut()} let raw=unsafe{System.alloc(layout)}; if layout.size()==4 {SIZE.store(layout.size(),Ordering::SeqCst)} raw }
 unsafe fn dealloc(&self,ptr:*mut u8,layout:Layout){unsafe{System.dealloc(ptr,layout)}}
}
#[global_allocator] static ALLOCATOR:TestAllocator=TestAllocator;
