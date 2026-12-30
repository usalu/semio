//! 🧪️ Isolates standard Arc::into_inner physical header release, not PagedBytes.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Meter;
static ALLOC: AtomicUsize = AtomicUsize::new(0);
static FREE: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 { let p=unsafe { System.alloc(layout) };if !p.is_null(){ALLOC.fetch_add(layout.size(),Ordering::SeqCst);}p }
    unsafe fn dealloc(&self, ptr:*mut u8, layout:Layout) { FREE.fetch_add(layout.size(),Ordering::SeqCst);unsafe { System.dealloc(ptr,layout) } }
}
#[global_allocator] static GLOBAL:Meter=Meter;
fn main(){
    for reversed in [false,true] {
        let before=ALLOC.load(Ordering::SeqCst);let owner=std::sync::Arc::new(77u64);let alloc=ALLOC.load(Ordering::SeqCst)-before;assert!(alloc>0);let alias=owner.clone();
        let (first,last)=if reversed{(alias,owner)}else{(owner,alias)};
        let before=FREE.load(Ordering::SeqCst);assert_eq!(std::sync::Arc::into_inner(first),None);assert_eq!(FREE.load(Ordering::SeqCst)-before,0);
        let before=FREE.load(Ordering::SeqCst);assert_eq!(std::sync::Arc::into_inner(last),Some(77));let freed=FREE.load(Ordering::SeqCst)-before;assert_eq!(freed,alloc);
    }
    println!("Arc shared-owner first/last header allocation and release matched in both orders");
}
