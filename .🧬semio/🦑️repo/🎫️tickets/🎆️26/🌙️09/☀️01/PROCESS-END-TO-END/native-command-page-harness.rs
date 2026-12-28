extern crate self as semio_framework;
extern crate self as semio_framework_value;
pub mod kernel { pub const COMMAND_MAXIMUM_BYTES: usize = 8 * 1024 * 1024; }
pub trait ByteReadSource: Sync {
 fn byte_len(&self)->usize;
 fn byte_at(&self,index:usize)->Option<u8>;
 fn read_bytes(&self,offset:usize,output:&mut [u8])->usize {
  let n=self.byte_len().saturating_sub(offset).min(output.len());
  for i in 0..n { let Some(x)=self.byte_at(offset+i) else{return i}; output[i]=x; }
  n
 }
}
impl ByteReadSource for [u8] {
 fn byte_len(&self)->usize{self.len()}
 fn byte_at(&self,index:usize)->Option<u8>{self.get(index).copied()}
}
impl ByteReadSource for Vec<u8> {
 fn byte_len(&self)->usize{self.len()}
 fn byte_at(&self,index:usize)->Option<u8>{self.get(index).copied()}
}
#[derive(Clone,Copy,Default)]
pub struct RetainedCloneGrant { pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize }
#[derive(Clone,Copy,Default)]
pub struct RetainedCloneProgress { pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize }
pub struct RetainedWorkOutcome<T> {pub result:Result<T,ValueError>,pub work:u128}
#[derive(Debug)] pub struct ValueError;
pub enum ValueRefusalKind{OwnershipLimit,InvariantViolated}
impl ValueError{pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self}}
#[path="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/📄️command-pages/🦀️.rs"] mod actual;
struct Short(Vec<u8>,usize);
impl ByteReadSource for Short{
 fn byte_len(&self)->usize{self.0.len()}
 fn byte_at(&self,index:usize)->Option<u8>{self.0.get(index).copied()}
 fn read_bytes(&self,offset:usize,out:&mut[u8])->usize{
  let n=self.1.min(out.len()).min(self.0.len().saturating_sub(offset));
  out[..n].copy_from_slice(&self.0[offset..offset+n]);n
 }
}
struct Changing(std::sync::atomic::AtomicUsize);
impl ByteReadSource for Changing {
 fn byte_len(&self)->usize { self.0.load(std::sync::atomic::Ordering::SeqCst) }
 fn byte_at(&self,i:usize)->Option<u8>{(i<self.byte_len()).then_some(7)}
}
fn vi(mut n:u64,out:&mut Vec<u8>){loop{let x=(n&127)as u8;n>>=7;out.push(x|if n>0{128}else{0});if n==0{break}}}
fn main(){
 for (seq,len,width) in [(0,0,1),(300,130,17),(16384,4103,4096),(u64::MAX,2100000,4096)]{
  let payload:Vec<u8>=(0..len).map(|i|(i%251)as u8).collect();let source=Short(payload.clone(),31);let view=vec![42,17,0];
  let mut wanted=vec![1];vi(seq,&mut wanted);vi(len as u64,&mut wanted);wanted.extend_from_slice(&payload);vi(view.len()as u64,&mut wanted);wanted.extend_from_slice(&view);
  let mut c=actual::CommandWireSource::new(seq,&source,&view).unwrap();
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:width+std::mem::size_of::<usize>(),maximum_depth:1,..Default::default()};
  let mut buf=vec![0;width];let denied=c.advance(&mut buf,RetainedCloneGrant{maximum_copy_bytes:0,..grant},1);assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().written,0);
  let mut found=Vec::new();while !c.is_complete(){let t=c.advance(&mut buf,grant,width as u64+1);let x=t.result.unwrap();assert!(x.written>0);assert_eq!(x.progress.copied_bytes,x.written+std::mem::size_of::<usize>());assert_eq!(t.work,1+x.written as u128);found.extend_from_slice(&buf[..x.written]);}
  assert_eq!(found,wanted);
  let mut cancelled=actual::CommandWireSource::new(seq,&source,&view).unwrap();cancelled.cancel();assert!(cancelled.advance(&mut buf,grant,1).result.is_err());
 }
 let command=Changing(8.into());let view=Changing(3.into());let mut c=actual::CommandWireSource::new(1,&command,&view).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:24,maximum_depth:1,..Default::default()};let mut out=[0xa5;16];assert!(c.advance(&mut out,grant,17).result.unwrap().written>0);let position=c.position();
 for changed in [&command,&view]{let before=changed.byte_len();changed.0.store(before+1,std::sync::atomic::Ordering::SeqCst);out.fill(0xa5);let step=c.advance(&mut out,grant,17);assert!(step.result.is_err());assert_eq!(c.position(),position);assert_eq!(out,[0xa5;16]);changed.0.store(before,std::sync::atomic::Ordering::SeqCst);}
 c.cancel();let step=c.advance(&mut out,grant,17);assert!(step.result.is_err());assert_eq!(step.work,0);assert_eq!(c.position(),position);assert_eq!(out,[0xa5;16]);
 println!("actual borrowed command source matched wire vectors and refused changed extents");
}
