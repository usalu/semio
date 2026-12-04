"""🧪 Exercise the actual XLSX central preflight producer with shaped native replies."""
from pathlib import Path
import subprocess, shutil, tempfile

root = Path.cwd()
ticket = Path(__file__).parent
source = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner/preflight-producer.rs"
shape = r"""
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_os_kernel;
pub use standards::v_ecma_376::subsets::base::schema::diff::protocol::*;
use std::marker::PhantomData;
#[derive(Debug,PartialEq,Eq)] pub struct ValueError; impl ValueError{pub fn invariant(_: &str)->Self{Self}}
#[derive(Debug,PartialEq,Eq)] pub struct OriginalRetirementFailure(pub u32);
pub struct RetainedAllocationEffect<'a>(pub PhantomData<&'a ()>);
pub struct RetainedCloneRef<'a,T>(&'a T);
impl<T> Copy for RetainedCloneRef<'_,T>{} impl<T> Clone for RetainedCloneRef<'_,T>{fn clone(&self)->Self{*self}}
pub mod native_decoding { pub struct NativeDecodeControl<'a>(pub std::marker::PhantomData<&'a ()>); }
pub mod retained_clone {
 use super::*;
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct OriginalSourceTurnIdentity(pub u8);
 #[derive(Debug,PartialEq,Eq)] pub enum RetainedCloneStep { Progress(u32), Complete(u32) }
 pub struct OriginalEffectReply<'a,T,E>{slot:&'a mut Option<Result<T,E>>}
 pub struct OriginalEffectReplyComplete<'a,T,E>(PhantomData<&'a (T,E)>);
 impl<'a,T,E> OriginalEffectReply<'a,T,E>{
  pub fn borrow(slot:&'a mut Option<Result<T,E>>)->Result<Self,ValueError>{Ok(Self{slot})}
  pub fn pending(self)->OriginalEffectReplyComplete<'a,T,E>{OriginalEffectReplyComplete(PhantomData)}
  pub fn complete(self,value:Result<T,E>)->OriginalEffectReplyComplete<'a,T,E>{*self.slot=Some(value);OriginalEffectReplyComplete(PhantomData)}
 }
 pub trait OriginalEffectProducer{
  type Output;type Failure;type Context<'a,'b> where 'b:'a;
  fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a;
  fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a;
  fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a;
  fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a;
 }
}
pub mod standards { pub mod v_ecma_376 {pub mod subsets {pub mod base {pub mod schema {
 pub mod snapshot {pub struct XlsxSnapshot;}
 pub mod diff {
  pub struct XlsxDiff;
  pub mod protocol {
   use crate::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneRef,ValueError,native_decoding::NativeDecodeControl,retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete}};
   use std::marker::PhantomData;
   #[derive(Debug,PartialEq,Eq)] pub enum RetainedDiffPreflightStep{Progress(u32),Admitted(u32,Vec<u8>),Refused(u32,Vec<u8>)}
   impl RetainedDiffPreflightStep{pub fn progress(&self)->u32{match self{Self::Progress(p)|Self::Admitted(p,_)|Self::Refused(p,_)=>*p}}}
   pub struct RetainedDiffOwner<P,D>{pub calls:Vec<bool>,pub next:Option<Result<RetainedDiffPreflightStep,OriginalRetirementFailure>>,pub types:PhantomData<(P,D)>}
   pub fn preflight_retained_diff_into<'r,P,D>(o:&mut RetainedDiffOwner<P,D>,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,P>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:&mut NativeDecodeControl<'_>,reply:OriginalEffectReply<'r,RetainedDiffPreflightStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedDiffPreflightStep,OriginalRetirementFailure>,ValueError>{o.calls.push(false);Ok(match o.next.take(){Some(v)=>reply.complete(v),None=>reply.pending()})}
   pub fn recover_preflight_retained_diff_into<'r,P,D>(o:&mut RetainedDiffOwner<P,D>,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,P>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:&mut NativeDecodeControl<'_>,reply:OriginalEffectReply<'r,RetainedDiffPreflightStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedDiffPreflightStep,OriginalRetirementFailure>,ValueError>{o.calls.push(true);Ok(match o.next.take(){Some(v)=>reply.complete(v),None=>reply.pending()})}
  }
 }
}}}}}
SOURCE
use producer::{PreflightCall,PreflightProducer};
use retained_clone::{OriginalEffectProducer,OriginalEffectReply,OriginalSourceTurnIdentity,RetainedCloneStep};
use standards::v_ecma_376::subsets::base::schema::{diff::{XlsxDiff,protocol::{RetainedDiffOwner,RetainedDiffPreflightStep as S}},snapshot::XlsxSnapshot};
fn main(){
 let (diff,original,post)=(XlsxDiff,XlsxSnapshot,XlsxSnapshot);
 let mut owner=RetainedDiffOwner{calls:Vec::new(),next:None,types:PhantomData};
 let mut control=native_decoding::NativeDecodeControl(PhantomData);let mut terminal=None;let mut effect=RetainedAllocationEffect(PhantomData);let mut producer=PreflightProducer;
 for (recover,next,expected) in [(false,None,None),(true,Some(Ok(S::Progress(4))),Some(Ok(RetainedCloneStep::Progress(4)))),(false,Some(Ok(S::Admitted(9,vec![7]))),Some(Ok(RetainedCloneStep::Progress(9))))]{
  owner.next=next;let mut result=None;let mut call=PreflightCall{owner:&mut owner,diff:RetainedCloneRef(&diff),original:RetainedCloneRef(&original),post:RetainedCloneRef(&post),control:&mut control,terminal:&mut terminal,source:Some(OriginalSourceTurnIdentity(5)),body:4096,maximum:32};
  assert_eq!(producer.source_turn(&call),Some(OriginalSourceTurnIdentity(5)));let reply=OriginalEffectReply::borrow(&mut result).unwrap();
  if recover{drop(producer.recover(&mut call,&mut effect,reply).unwrap())}else{drop(producer.receive(&mut call,&mut effect,reply).unwrap())};assert_eq!(result,expected);
 }
 assert_eq!(owner.calls,[false,true,false]);assert_eq!(terminal,Some(S::Admitted(9,vec![7])));
 {let call=PreflightCall{owner:&mut owner,diff:RetainedCloneRef(&diff),original:RetainedCloneRef(&original),post:RetainedCloneRef(&post),control:&mut control,terminal:&mut terminal,source:None,body:4096,maximum:32};assert!(producer.validate_context(&call).is_err());}
 terminal=None;owner.next=Some(Ok(S::Refused(6,vec![2])));let mut refused=None;
 {let mut call=PreflightCall{owner:&mut owner,diff:RetainedCloneRef(&diff),original:RetainedCloneRef(&original),post:RetainedCloneRef(&post),control:&mut control,terminal:&mut terminal,source:None,body:4096,maximum:32};drop(producer.receive(&mut call,&mut effect,OriginalEffectReply::borrow(&mut refused).unwrap()).unwrap());}
 assert_eq!(refused,Some(Ok(RetainedCloneStep::Progress(6))));assert_eq!(terminal,Some(S::Refused(6,vec![2])));
 terminal=None;owner.next=Some(Err(OriginalRetirementFailure(13)));let mut out=None;
 let mut call=PreflightCall{owner:&mut owner,diff:RetainedCloneRef(&diff),original:RetainedCloneRef(&original),post:RetainedCloneRef(&post),control:&mut control,terminal:&mut terminal,source:None,body:4096,maximum:32};
 drop(producer.receive(&mut call,&mut effect,OriginalEffectReply::borrow(&mut out).unwrap()).unwrap());assert_eq!(out,Some(Err(OriginalRetirementFailure(13))));assert_eq!(terminal,None);
 println!("actual preflight producer: pending, recovery, terminal custody and failure passed");
}
""".replace("SOURCE", '#[path="' + str(source) + '"] mod producer;')
with tempfile.TemporaryDirectory(prefix="central-preflight-", dir=ticket / "🗑️generated") as folder:
    src = Path(folder) / "law.rs"
    exe = Path(folder) / "law"
    src.write_text(shape)
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-Awarnings", str(src), "-o", str(exe)], check=True, timeout=30)
    subprocess.run([str(exe)], check=True, timeout=10)
