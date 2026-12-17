//! 🪪️ Original Source witness for a future reserved clipboard request mint.
use semio_framework_job::{OriginalSourceBinding,StepContext,OperationId,Generation};
use semio_framework_value::ValueError;
use semio_plugin_actor_host::Host;

/// 🔒️ Captures only the live original operation and its actual actor-scoped host.
pub struct ClipboardSourceWitness<'a>{host:&'a Host,instance:u32,binding:OriginalSourceBinding}
/// 🧾️ Non-wire identity returned only while the same original Source remains live.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ClipboardSourceIdentity{instance:u32,operation:OperationId,generation:Generation}
impl<'a> ClipboardSourceWitness<'a>{
    /// 🌱️ Binds the original Source and actor before a request can be reserved.
    pub fn capture(host:&'a Host,cx:&StepContext<'_>)->Result<Self,ValueError>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if cx.is_cancelled(){return Err(ValueError::invariant("clipboard source is cancelled"));}
        Ok(Self{host,instance:host.scoped_instance(),binding:OriginalSourceBinding::borrow(cx)})
    }
    /// 🎟️ Rechecks the same source, actor and cancellation immediately before reservation.
    pub fn identity(&self,host:&Host,cx:&StepContext<'_>)->Result<ClipboardSourceIdentity,ValueError>{
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if cx.is_cancelled()||!std::ptr::eq(self.host,host)||self.instance!=host.scoped_instance()||!self.binding.matches(cx){return Err(ValueError::invariant("clipboard request lost its original owner"));}
        Ok(ClipboardSourceIdentity{instance:self.instance,operation:self.binding.operation(),generation:self.binding.generation()})
    }
}
impl ClipboardSourceIdentity{
    /// 🔎️ Exposes the actor for a registry-owned, source-checked mint.
    pub fn instance(self)->u32{self.instance}
    /// 🔎️ Exposes the operation for a registry-owned, source-checked mint.
    pub fn operation(self)->OperationId{self.operation}
    /// 🔎️ Exposes the generation for a registry-owned, source-checked mint.
    pub fn generation(self)->Generation{self.generation}
}
