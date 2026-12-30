mod qualified {
 use super::*;
 struct OwnedPages{pages:Vec<Box<[u8]>>,len:usize}
 impl ByteReadSource for OwnedPages{fn byte_len(&self)->usize{self.len}fn byte_at(&self,i:usize)->Option<u8>{self.pages.get(i/4096)?.get(i%4096).copied()}fn contiguous_fragment(&self,i:usize)->Option<&[u8]>{self.pages.get(i/4096)?.get(i%4096..).filter(|x|!x.is_empty())}}
 pub struct QualifiedBytes{pages:OwnedPages,turn:OriginalSourceTurn}
 impl QualifiedBytes{pub fn fixture(bytes:&[u8])->Self{let issuer=OriginalSourceTurnIssuer::new();let turn=issuer.issue().unwrap();Self{pages:OwnedPages{pages:bytes.chunks(4096).map(|p|p.into()).collect(),len:bytes.len()},turn}}}
 pub struct Owner{source:QualifiedBytes,job:JpegDecodeJob}
 pub fn quote()->usize{size_of::<Option<QualifiedBytes>>()+size_of::<Option<Owner>>()+size_of::<JpegDecodeJob>()}
 pub fn birth(slot:&mut Option<QualifiedBytes>,out:&mut Option<Owner>,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,JpegDecodeError>{
  if out.is_some(){return Err(JpegDecodeError::Invalid("destination occupied"))}let source=slot.as_ref().ok_or(JpegDecodeError::Invalid("source absent"))?;let g=effect.grant();if g.maximum_items==0||g.maximum_depth<5||g.maximum_copy_bytes<quote()||effect.remaining_work_units().unwrap_or(0)<13{return Ok(false)}if !matches!(effect.performed(1),Ok(true)){return Err(JpegDecodeError::WorkLimit)}
  let input=JpegDecodeInput{source_depth:5,max_pixels:1_000_000,max_bytes:8*1024*1024,max_segments:256,max_working_bytes:64*1024*1024};let job=JpegDecodeJob::new(input,&source.pages,source.turn.identity(),effect).map_err(|(e,_)|e)?;let source=slot.take().unwrap();*out=Some(Owner{source,job});Ok(true)
 }
 impl Owner{
  pub fn progress(&self)->JpegDecodeProgress{self.job.progress()}
  pub fn next(&self)->(u64,usize,usize){(self.job.next_work_unit_demand(),self.job.next_depth_demand(),self.job.next_capacity_byte_demand())}
  pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(JpegDecodeProgress,semio_framework_value::retained_clone::RetainedCloneProgress),JpegDecodeError>{self.job.advance(&self.source.pages,self.source.turn.identity(),effect)}
  pub fn output(&self)->&[u8]{&self.job.result().unwrap().pixels}
  pub fn cancel(&mut self){self.job.cancel()}
 }
}
fn grant(depth:usize,copy:usize,capacity:usize)->semio_framework_value::Grant{semio_framework_value::Grant{maximum_items:1,maximum_depth:depth,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity}}
fn main(){
 let args:Vec<_>=std::env::args_os().collect();let bytes=std::fs::read(&args[1]).unwrap();
 let mut bad=Some(qualified::QualifiedBytes::fixture(&[0,0,0,0]));let mut empty=None;let mut room=13;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,qualified::quote(),0),actual:None};assert!(matches!(qualified::birth(&mut bad,&mut empty,&mut e),Err(JpegDecodeError::Invalid(_))));assert!(bad.is_some()&&empty.is_none());assert_eq!(room,0);
 let mut pending=Some(qualified::QualifiedBytes::fixture(&bytes));let mut cancelled=None;let mut room=13;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,qualified::quote(),0),actual:None};assert!(qualified::birth(&mut pending,&mut cancelled,&mut e).unwrap());let mut cancelled=cancelled.unwrap();for _ in 0..8{let(q,_,cap)=cancelled.next();let mut room=q;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,8192,cap),actual:None};cancelled.advance(&mut e).unwrap();}cancelled.cancel();let mut room=4096;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,8192,0),actual:None};assert!(matches!(cancelled.advance(&mut e),Err(JpegDecodeError::Cancelled)));assert_eq!(room,4096);
 let mut source=Some(qualified::QualifiedBytes::fixture(&bytes));let mut out=None;
 let mut room=12;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,qualified::quote(),0),actual:None};assert!(!qualified::birth(&mut source,&mut out,&mut e).unwrap());assert_eq!(room,12);assert!(source.is_some()&&out.is_none());
 let mut room=13;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,qualified::quote()-1,0),actual:None};assert!(!qualified::birth(&mut source,&mut out,&mut e).unwrap());assert_eq!(room,13);assert!(source.is_some()&&out.is_none());
 let mut room=13;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,qualified::quote(),0),actual:None};assert!(qualified::birth(&mut source,&mut out,&mut e).unwrap());assert_eq!(room,0);assert!(source.is_none());let mut owner=Box::new(out.take().unwrap());let mut calls=0;
 while !owner.progress().done{let (q,depth,cap)=owner.next();assert!(q<=4096);let before=owner.progress();let mut room=q-1;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,8192,cap),actual:None};let (same,receipt)=owner.advance(&mut e).unwrap();assert_eq!(same,before);assert_eq!(receipt.copied_items,0);if depth>1{let mut room=q;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(depth-1,8192,cap),actual:None};let (same,receipt)=owner.advance(&mut e).unwrap();assert_eq!(same,before);assert_eq!(receipt.copied_items,0);}let mut room=q;let mut e=RetainedAllocationEffect{allowance:&mut room,grant:grant(16,8192,cap),actual:None};let(_,receipt)=owner.advance(&mut e).unwrap();assert_eq!(receipt.copied_items,1);calls+=1;assert!(calls<1_000_000)}
 std::fs::write(&args[2],owner.output()).unwrap();println!("bytes={} work={} turns={}",bytes.len(),owner.progress().work,calls)
}
