//! 🧪 Validate source list retirement against actual allocator release sizes.

extern crate self as semio_framework_job;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
use std::alloc::{GlobalAlloc,Layout,System}; use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Count; static RECORD:AtomicBool=AtomicBool::new(false); static RELEASED:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count { unsafe fn alloc(&self,l:Layout)->*mut u8 {unsafe{System.alloc(l)}} unsafe fn dealloc(&self,p:*mut u8,l:Layout){if RECORD.load(Ordering::SeqCst){RELEASED.fetch_add(l.size(),Ordering::SeqCst);}unsafe{System.dealloc(p,l)}} }
#[global_allocator] static ALLOC:Count=Count;
#[path = "canvas-source-list-retirement-dec13.rs"] mod retirement;
use retirement::CanvasSourceListRetirement;

#[test] fn exact_release_and_refusal() {
    let mut list=Vec::with_capacity(9); let mut a=String::with_capacity(31); a.push('a');
    let mut value=String::with_capacity(55);value.push('v');list.push((a,value));list.push((String::with_capacity(7),String::new()));
    let mut owner=CanvasSourceListRetirement::new(list); let mut count=0;
    while !owner.is_empty() {
        let demand=owner.next_demand().unwrap();let (_,receipt)=owner.close_step(RetainedCloneGrant::default()).unwrap();assert_eq!(receipt.copied_items,0);
        RELEASED.store(0,Ordering::SeqCst);RECORD.store(true,Ordering::SeqCst);
        let (_,receipt)=owner.close_step(demand).unwrap();RECORD.store(false,Ordering::SeqCst);
        assert_eq!(receipt.copied_items,1);assert_eq!(receipt.released_bytes,demand.maximum_release_bytes);assert_eq!(RELEASED.load(Ordering::SeqCst),receipt.released_bytes);count+=1;
    }
    assert_eq!(count,6);assert!(owner.close_step(RetainedCloneGrant::default()).unwrap().0);
}
