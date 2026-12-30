extern crate self as semio_framework_value;
extern crate self as semio_framework_deflate;
#[derive(Clone, Copy, Debug, Default)]
pub struct RetirementDemand { pub copy_bytes:usize, pub capacity_bytes:usize, pub release_bytes:usize, pub depth:usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind { AllocationFailed, InvariantViolated, OwnershipLimit }
PATHS
#[derive(Debug,PartialEq,Eq)] pub struct RasterImage { width:u32, height:u32, pixels:Vec<u8> }
#[derive(Debug,PartialEq,Eq)] pub enum RasterError { Codec(String) }
CRC
PAGE_FUNCTION
fn baseline(input: &[u8]) -> Result<RasterImage,RasterError> { baseline_codec::decode_png(input) }
mod baseline_codec { use super::*; BASELINE }
use std::{alloc::{GlobalAlloc, Layout, System}, sync::atomic::{AtomicUsize, Ordering::Relaxed}};
static WATCH: AtomicUsize = AtomicUsize::new(0);
static REFUSE: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
struct Observer;
unsafe impl GlobalAlloc for Observer {
    unsafe fn alloc(&self, layout:Layout)->*mut u8 {
        if layout.size()==WATCH.load(Relaxed) { COUNT.fetch_add(1,Relaxed); }
        if layout.size()==REFUSE.load(Relaxed) { return std::ptr::null_mut(); }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, addr:*mut u8, layout:Layout){unsafe {System.dealloc(addr,layout)}}
}
#[global_allocator] static OBSERVER:Observer=Observer;
fn observed<F:FnOnce()->Result<RasterImage,RasterError>>(bytes:usize, decode:F)->(usize,RasterImage){
    WATCH.store(bytes,Relaxed); COUNT.store(0,Relaxed);
    let output=decode();
    WATCH.store(0,Relaxed);
    (COUNT.load(Relaxed),output.unwrap())
}
fn main(){
    let mut args=std::env::args_os().skip(1);
    let file=args.next().unwrap(); let output=args.next().unwrap();
    let inputs=std::fs::read(file).unwrap();
    let duplicate=inputs.clone();
    let (b,old)=observed(inputs.len(),||baseline(&inputs));
    let (c,new)=observed(duplicate.len(),||decode_png_owned(duplicate));
    assert_eq!(decode_png(&inputs).unwrap(), old);
    assert_eq!(old,new);
    assert!(b>c);
    let len=new.pixels.len();
    std::fs::write(output,&new.pixels).unwrap();
    let invalid=inputs[..inputs.len()-2].to_vec();
    assert_eq!(baseline(&invalid),decode_png_owned(invalid.clone()));
    if args.next().is_some() {
        REFUSE.store(len,Relaxed);
        let result=decode_png_owned(inputs);
        REFUSE.store(0,Relaxed);
        assert!(result.is_err());
    }
    println!("{b} {c} {} {} {}",new.width,new.height,len);
    PAGE_TESTS
}
