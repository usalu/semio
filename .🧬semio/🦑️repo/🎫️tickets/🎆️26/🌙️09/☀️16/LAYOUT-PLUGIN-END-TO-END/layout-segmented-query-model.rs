extern crate self as semio_framework_actor;
extern crate self as semio_framework_job;
use std::mem::size_of;

#[derive(Debug,PartialEq,Eq)]
enum ValueRefusalKind { OwnershipLimit, AllocationFailed, InvalidValue, InvariantViolated }
#[derive(Debug)]
struct ValueError(ValueRefusalKind, &'static str);
impl ValueError { fn literal(kind:ValueRefusalKind,text:&'static str)->Self{Self(kind,text)} }
type OriginalTurnFailure=ValueError;
struct OriginalJobSource{job:u64,kind:String,input:Option<Vec<u8>>,checkpoint:Option<Vec<u8>>}
fn refused()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"inconsistent retained input")}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct OriginalSourceBinding(u64);
impl OriginalSourceBinding{
 fn borrow(cx:&StepContext<'_>)->Self{Self(cx.id)}
 fn matches(self,cx:&StepContext<'_>)->bool{self.0==cx.id}
 fn validate_borrowed_context(self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.matches(cx){Ok(())}else{Err(refused())}}
}
#[derive(Clone,Copy)]
struct Grant{maximum_items:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_depth:usize}
#[derive(Default)]
struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize}
struct StepContext<'a>{id:u64,cancelled:bool,grant:Grant, fuel:u64,_marker:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<OriginalSourceBinding,OriginalTurnFailure>{Ok(OriginalSourceBinding(self.id))}
 fn retained_grant(&self)->Grant{self.grant}
 fn should_yield(&self)->bool{false}
 fn is_cancelled(&self)->bool{self.cancelled}
 fn fuel_remaining(&self)->u64{self.fuel}
 fn consume_fuel(&mut self,amount:u64){self.fuel=self.fuel.checked_sub(amount).unwrap()}
 fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{
 assert!(self.grant.maximum_items>=p.copied_items&&self.grant.maximum_copy_bytes>=p.copied_bytes&&self.grant.maximum_capacity_bytes>=p.retained_capacity_bytes);
 self.grant.maximum_items-=p.copied_items;
 self.grant.maximum_copy_bytes-=p.copied_bytes;
 self.grant.maximum_capacity_bytes-=p.retained_capacity_bytes;
 Ok(())
 }
}
fn turn() -> StepContext<'static>{
 StepContext{id:29,cancelled:false,grant:Grant{maximum_items:8,maximum_copy_bytes:16_416,maximum_capacity_bytes:80*1024*1024,maximum_depth:16},fuel:17_000,_marker:std::marker::PhantomData}
}
struct Encoder;
impl Encoder{fn terminal_is_empty(&self)->bool{true}}
#[derive(PartialEq,Eq)]
enum Phase{Encode,Begin,Payload,Ready,Closing}
struct GuestRelayUnitFlow{binding:Option<OriginalSourceBinding>,phase:Phase,encoder:Encoder,input:std::mem::ManuallyDrop<Option<Vec<u8>>>}
impl GuestRelayUnitFlow {fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{if self.binding.is_none_or(|b|b.matches(cx)){Ok(())}else{Err(refused())}}}
fn metadata(cx:&mut StepContext<'_>,_:bool)->Result<bool,OriginalTurnFailure>{Ok(!cx.cancelled)}
struct GuestRelayInferenceInput{encoder:Encoder,payload:Option<Vec<u8>>,unit:GuestRelayUnitFlow,phase:Phase,job:u64,kind:&'static str,raw_source:Option<(OriginalSourceBinding,byte_view::GuestRelayByteIdentity)>}
impl GuestRelayInferenceInput {
 fn new()->Self{Self{encoder:Encoder,payload:None,unit:GuestRelayUnitFlow{binding:None,phase:Phase::Encode,encoder:Encoder,input:std::mem::ManuallyDrop::new(None)},phase:Phase::Payload,job:89,kind:"layout.original-query",raw_source:None}}
}
struct ArtifactPair{pack:Vec<u8>,spr:Vec<u8>}
#[derive(Debug)]
struct AuthorityError(&'static str);
fn catalog(text:&'static str)->AuthorityError {AuthorityError(text)}
