//! 🔐️ Keeps the authenticated query lease on the admitting operation Source.
use super::*;
use semio_plugin_host_guest_runtime::OriginalHostLease;

#[derive(Default)]
pub(super) struct QueryLeaseSlot { lease: Option<Box<dyn OriginalHostLease>> }
impl QueryLeaseSlot {
    /// 📥️ The trusted callback may use only the current Source and its narrowed remaining grant.
    pub(super) fn acquire(&mut self, acquire: &mut crate::OriginalQueryLeaseAcquirer<'_>, cx: &mut StepContext<'_>) -> Result<bool,OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if cx.is_cancelled(){return Err(ValueError::literal(ValueRefusalKind::Canceled,"original query lease admission was cancelled").into())}
        if let Some(lease)=self.lease.as_ref(){if !lease.source().matches(cx)||cx.original_source_epoch().is_none_or(|epoch|epoch<lease.epoch()){return Err(refused("original query lease changed Source or epoch").into())}return Ok(true)}
        let bytes=size_of::<Option<Box<dyn OriginalHostLease>>>();let grant=cx.retained_grant();
        if cx.should_yield()||cx.fuel_remaining()<2||grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}
        cx.consume_fuel(1);
        let child=semio_framework_value::RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-bytes,..grant};let mut received=None;
        let result=cx.with_retained_loan(child,|cx|{received=acquire(cx)?;Ok(())});
        if received.is_some(){self.lease=received;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;}
        result?;
        if let Some(lease)=self.lease.as_ref(){if !lease.source().matches(cx)||cx.original_source_epoch().is_none_or(|epoch|epoch<lease.epoch()){return Err(refused("original query lease changed Source or epoch").into())}return Ok(true)}Ok(false)
    }
    pub(super) fn pending(&mut self)->&mut Option<Box<dyn OriginalHostLease>>{&mut self.lease}
    pub(super) fn is_empty(&self)->bool{self.lease.is_none()}
    /// 🧹️ Retires an untransferred lease on its actual Source before dropping its box.
    pub(super) fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let Some(lease)=self.lease.as_mut()else{return Ok(true)};if !lease.close_step(cx)?||!lease.terminal_is_empty(){return Ok(false)}
        if cx.fuel_remaining()==0||!retirement_metadata(cx,size_of::<Option<Box<dyn OriginalHostLease>>>())?{return Ok(false)}self.lease.take();Ok(true)
    }
}
impl Drop for QueryLeaseSlot{fn drop(&mut self){assert!(std::thread::panicking()||self.lease.is_none(),"query lease must retire on its original Source")}}

#[cfg(test)]
#[path="🔐️query-lease-tests.rs"]
mod tests;
