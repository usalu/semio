//! 🔐️ Detached one-slot source-bound lane law; this is not the runtime request registry.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext,OperationId,Generation};
use semio_framework_value::{RetainedCloneProgress,ValueError};
use semio_plugin_actor_host::Host;
use std::sync::atomic::{AtomicU64,Ordering};
static NEXT_OWNER:AtomicU64=AtomicU64::new(1);
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Queued,Issued}
#[derive(Clone,Copy)]
struct Slot{id:u64,phase:Phase}
/// 🪪️ A reply handle whose fields can only be minted inside this module.
#[derive(Clone,Copy)]
pub(crate) struct PrivateReceiver{owner:u64,id:u64,binding:OriginalSourceBinding}
/// 📨️ A reactor-only packet with identity derived from the bound original Source.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct PrivatePacket{instance:u32,operation:OperationId,generation:Generation,request:u64}
impl PrivatePacket{
 pub(crate) fn instance(self)->u32{self.instance}
 pub(crate) fn request(self)->u64{self.request}
}
/// 🔐️ One separately owned outbox and response slot for the exact Host and Source.
pub(crate) struct PrivateOutbox<'a>{host:&'a Host,binding:OriginalSourceBinding,owner:u64,next:u64,slot:Option<Slot>}
fn pay(cx:&mut StepContext<'_>,bytes:usize)->Result<bool,OriginalTurnFailure>{
 let grant=cx.retained_grant();
 if cx.should_yield()||cx.fuel_remaining()==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
 cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)
}
impl<'a> PrivateOutbox<'a>{
 /// 🌱️ Binds a private lane to the original owner without taking a guest-built effect.
 pub(crate) fn capture(host:&'a Host,cx:&mut StepContext<'_>)->Result<Option<Self>,OriginalTurnFailure>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;if cx.is_cancelled(){return Err(ValueError::invariant("clipboard source cancelled").into())}
  if !pay(cx,std::mem::size_of::<Self>())?{return Ok(None)}
  let owner=NEXT_OWNER.fetch_update(Ordering::Relaxed,Ordering::Relaxed,|id|id.checked_add(1)).map_err(|_|ValueError::invariant("clipboard owner exhausted"))?;
  Ok(Some(Self{host,binding:OriginalSourceBinding::borrow(cx),owner,next:0,slot:None}))
 }
 fn source(&self,host:&Host,cx:&StepContext<'_>,allow_cancelled:bool)->Result<(),ValueError>{
  cx.original_source_parent()?.validate_borrowed_context(cx)?;
  if !std::ptr::eq(self.host,host)||!self.binding.matches(cx)||(!allow_cancelled&&cx.is_cancelled()){return Err(ValueError::invariant("clipboard source mismatch"))}Ok(())
 }
 /// 🎟️ Atomically reserves the private packet and its Source-bound receiver.
 pub(crate) fn admit(&mut self,host:&Host,cx:&mut StepContext<'_>)->Result<Option<PrivateReceiver>,OriginalTurnFailure>{
  self.source(host,cx,false)?;if self.slot.is_some(){return Ok(None)}
  let id=self.next.checked_add(1).ok_or_else(||ValueError::invariant("clipboard request exhausted"))?;
  if !pay(cx,std::mem::size_of::<Slot>()+std::mem::size_of::<PrivateReceiver>())?{return Ok(None)}
  self.next=id;self.slot=Some(Slot{id,phase:Phase::Queued});Ok(Some(PrivateReceiver{owner:self.owner,id,binding:self.binding}))
 }
 /// 📤️ The reactor takes only a sealed private member, once.
 pub(crate) fn issue(&mut self,host:&Host,cx:&mut StepContext<'_>)->Result<Option<PrivatePacket>,OriginalTurnFailure>{
  self.source(host,cx,false)?;let Some(slot)=self.slot else{return Ok(None)};if slot.phase!=Phase::Queued{return Ok(None)}
  if !pay(cx,std::mem::size_of::<PrivatePacket>())?{return Ok(None)}
  self.slot=Some(Slot{id:slot.id,phase:Phase::Issued});Ok(Some(PrivatePacket{instance:host.scoped_instance(),operation:self.binding.operation(),generation:self.binding.generation(),request:slot.id}))
 }
 /// 📥️ Completes only the issued request paired with this exact private receiver.
 pub(crate) fn complete(&mut self,host:&Host,cx:&mut StepContext<'_>,receiver:&PrivateReceiver,request:u64)->Result<bool,OriginalTurnFailure>{
  self.source(host,cx,false)?;let Some(slot)=self.slot else{return Ok(false)};
  if slot.phase!=Phase::Issued||slot.id!=request||receiver.id!=slot.id||receiver.owner!=self.owner||receiver.binding!=self.binding{return Ok(false)}
  if !pay(cx,std::mem::size_of::<Option<Slot>>())?{return Ok(false)}self.slot=None;Ok(true)
 }
 /// 🚫️ Revokes queued or issued custody on the exact original Source.
 pub(crate) fn cancel(&mut self,host:&Host,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.source(host,cx,true)?;if self.slot.is_none(){return Ok(true)}
  if !pay(cx,std::mem::size_of::<Option<Slot>>())?{return Ok(false)}self.slot=None;Ok(true)
 }
}
