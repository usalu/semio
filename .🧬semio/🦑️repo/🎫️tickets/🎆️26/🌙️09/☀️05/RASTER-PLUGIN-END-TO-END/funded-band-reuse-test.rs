//! 🧪️ Isolated state-machine witness; the value effect below is a deterministic test double.
extern crate self as semio_framework_value;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedCloneGrant { pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedCloneProgress { pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize }
pub struct RetainedAllocationEffect<'a> { grant:RetainedCloneGrant, work:u64, actual:&'a mut Option<usize> }
impl<'a> RetainedAllocationEffect<'a> {
 pub fn grant(&self)->RetainedCloneGrant {self.grant}
 pub fn remaining_work_units(&self)->Result<u64,()> {Ok(self.work)}
 pub fn actual(&mut self)->&mut Option<usize> {self.actual}
 pub fn performed(&mut self,n:u64)->Result<bool,()> {if n>self.work{return Ok(false)}self.work-=n;Ok(true)}
}
#[path="funded-band-candidate-extracted.rs"] mod candidate;
use candidate::{BandError,FundedBand,HeldBand};
fn run<T>(grant:RetainedCloneGrant,work:u64,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->(T,Option<usize>){let mut actual=None;let mut effect=RetainedAllocationEffect{grant,work,actual:&mut actual};let value=f(&mut effect);(value,actual)}
fn grant(copy:usize,capacity:usize)->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:0,maximum_depth:1}}
#[test]
fn borrowed_jpeg_band_survives_short_reverse_flush_and_reuses_allocation(){
 for line in include_str!("funded-band-reuse.tsv").lines(){
 let r:Vec<usize>=line.split('\t').map(|s|s.parse().unwrap()).collect();
 let(width,height,jpeg_rows,first,second,first_bytes,remaining)=(r[0],r[1],r[2],r[3],r[4],r[5],r[6]);
 assert!(height>128);let stride=width*4;let source:Vec<u8>=(0..stride*jpeg_rows).map(|i|(i%251) as u8).collect();
 let mut jpeg=HeldBand::new(0,stride,&source).unwrap();let mut band=FundedBand::new_with_first(width,128,first).unwrap();
 let (denied,actual)=run(grant(0,0),0,|e|jpeg.offer(&mut band,0,&source,e).unwrap());assert_eq!(denied.0,0);assert_eq!(jpeg.consumed(),0);assert_eq!(actual,None);
 let ((n,receipt),actual)=run(grant(std::mem::size_of::<Vec<u8>>(),stride*128),1,|e|jpeg.offer(&mut band,0,&source,e).unwrap());assert_eq!(n,0);assert_eq!(receipt.retained_capacity_bytes,actual.unwrap());
 let ((n,_),_)=run(grant(5,0),5,|e|jpeg.offer(&mut band,0,&source,e).unwrap());assert_eq!(n,5);assert_eq!(jpeg.consumed(),5);
 let ((n,_),_)=run(grant(99,0),99,|e|jpeg.offer(&mut band,0,&source,e).unwrap());assert_eq!(n,first_bytes-5);assert_eq!(band.bytes().unwrap(),&source[..first_bytes]);assert_eq!(jpeg.remaining(),remaining);assert!(!jpeg.ready_to_resume());
 let pointer=band.bytes().unwrap().as_ptr();let changed=source.clone();assert_eq!(run(grant(1,0),1,|e|jpeg.offer(&mut band,0,&changed,e)).0,Err(BandError::Invalid));
 let (denied,_)=run(grant(0,0),0,|e|band.finish_filing(second,e).unwrap());assert_eq!(denied,RetainedCloneProgress::default());assert_eq!(band.bytes().unwrap().as_ptr(),pointer);assert_eq!(jpeg.consumed(),first_bytes);
 let (done,_)=run(grant(0,0),1,|e|band.finish_filing(second,e).unwrap());assert_eq!(done.copied_items,1);assert!(band.bytes().is_none());
 let ((n,_),_)=run(grant(remaining,0),remaining as u64,|e|jpeg.offer(&mut band,0,&source,e).unwrap());assert_eq!(n,remaining);assert!(jpeg.ready_to_resume());assert_eq!(band.accepted(),remaining);
 let rest=vec![7u8;stride*(second-jpeg_rows+first)];let ((n,_),_)=run(grant(rest.len(),0),rest.len() as u64,|e|band.advance(&rest,e).unwrap());assert_eq!(n,rest.len());assert_eq!(band.bytes().unwrap().as_ptr(),pointer);let expected=[&source[first_bytes..],rest.as_slice()].concat();assert_eq!(band.bytes().unwrap(),expected);
 let (closed,_)=run(grant(0,0),1,|e|band.finish_filing(0,e).unwrap());assert_eq!(closed.copied_items,1);assert!(band.bytes().is_none());assert_eq!(band.accepted(),0);assert_eq!(run(grant(99,0),99,|e|band.advance(&source,e)).0,Err(BandError::Invalid));
 }
}
#[test]
fn denied_axes_leave_state_unchanged_and_cancel_keeps_owned_bytes(){
 let data=[1u8;16];let meta=std::mem::size_of::<Vec<u8>>();assert!(FundedBand::new(4,4).is_ok());let mut b=FundedBand::new_with_first(4,4,1).unwrap();
 for g in [RetainedCloneGrant::default(),RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:meta,maximum_capacity_bytes:64,maximum_release_bytes:0,maximum_depth:1},RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:64,maximum_release_bytes:0,maximum_depth:1},RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:meta,maximum_capacity_bytes:63,maximum_release_bytes:0,maximum_depth:1},RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:meta,maximum_capacity_bytes:64,maximum_release_bytes:0,maximum_depth:0}] {let ((n,r),a)=run(g,1,|e|b.advance(&data,e).unwrap());assert_eq!((n,r,a),(0,RetainedCloneProgress::default(),None));assert_eq!(b.accepted(),0);}
 assert_eq!(run(grant(0,0),1,|e|b.finish_filing(1,e)).0,Err(BandError::Invalid));
 let _=run(grant(std::mem::size_of::<Vec<u8>>(),64),1,|e|b.advance(&data,e).unwrap());let ((zero,_),_)=run(grant(7,0),0,|e|b.advance(&data,e).unwrap());assert_eq!(zero,0);assert_eq!(b.accepted(),0);let ((n,_),_)=run(grant(3,0),3,|e|b.advance(&data,e).unwrap());assert_eq!(n,3);let ((n,_),_)=run(grant(7,0),2,|e|b.advance(&data[3..],e).unwrap());assert_eq!(n,2);b.cancel();assert_eq!(b.accepted(),5);assert!(b.bytes().is_none());assert_eq!(run(grant(99,0),99,|e|b.advance(&data,e)).0,Err(BandError::Cancelled));
}
