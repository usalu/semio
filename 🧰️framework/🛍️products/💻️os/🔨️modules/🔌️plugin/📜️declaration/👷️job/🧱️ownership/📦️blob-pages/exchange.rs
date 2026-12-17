//! 📮️ Single-slot page ownership exchange between a retained job and its actor.
use semio_framework_value::retirement::controlled::RetainedOwnerGate;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::retained_clone_grant_admits};
use semio_framework_job::OriginalSourceTurnIdentity;
use super::guard::VerifiedDispatch;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"scoped blob page exchange refused")}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]pub struct PageScope{pub instance:u32,pub generation:u64,pub operation:u64,pub index:u32,pub digest:[u8;32]}
#[derive(Debug)]pub struct PageRequest{pub scope:PageScope,pub bytes:Vec<u8>}
pub struct Cancel<C> { pub identity: C, pub drained: bool }
enum Slot<R,C>{Empty,Queued(PageRequest),Waiting{scope:PageScope,receiver:R},Awaiting(PageScope,Option<Cancel<C>>)}
pub struct PageExchange<R,C=()>{source:OriginalSourceTurnIdentity,mounted:RetainedOwnerGate<Option<semio_framework_job::Operation>>,slot:RetainedOwnerGate<Slot<R,C>>}
impl<R,C> PageExchange<R,C>{
 pub fn new(source:OriginalSourceTurnIdentity)->Self{Self{source,mounted:RetainedOwnerGate::new(None),slot:RetainedOwnerGate::new(Slot::Empty)}}
 pub fn mounted_operation(&self)->Option<semio_framework_job::Operation>{self.mounted.try_lock().ok().and_then(|mounted|*mounted)}
 pub fn source_identity(&self)->OriginalSourceTurnIdentity{self.source}
 pub fn terminal_is_empty(&self)->bool{self.slot.try_lock().is_ok_and(|slot|matches!(*slot,Slot::Empty))}
 pub fn submit(&self,request:&mut Option<PageRequest>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if !dispatch.permits_source(self.source,effect){return Err(invalid())}let Some(page)=request.as_ref()else{return Err(invalid())};if page.bytes.len()<56||page.bytes.len()>65536{return Err(invalid())}let Ok(mut slot)=self.slot.try_lock()else{return Ok(Default::default())};if !matches!(*slot,Slot::Empty){return Ok(Default::default())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<PageRequest>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}*slot=Slot::Queued(request.take().unwrap());Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 pub fn actor_submit<E>(&self,submit:impl FnOnce(PageRequest)->Result<R,(E,PageRequest)>)->Result<bool,E>{let Ok(mut slot)=self.slot.try_lock()else{return Ok(false)};if !matches!(*slot,Slot::Queued(_)){return Ok(false)}let Slot::Queued(page)=std::mem::replace(&mut *slot,Slot::Empty)else{unreachable!()};let scope=page.scope;match submit(page){Ok(receiver)=>{*slot=Slot::Waiting{scope,receiver};Ok(true)},Err((error,page))=>{*slot=Slot::Queued(page);Err(error)}}}
 pub fn take_receiver(&self,scope:PageScope,receiver:&mut Option<R>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if !dispatch.permits_source(self.source,effect)||receiver.is_some(){return Err(invalid())}let Ok(mut slot)=self.slot.try_lock()else{return Ok(Default::default())};let Slot::Waiting{scope:found,..}=&*slot else{return Ok(Default::default())};if *found!=scope{return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<R>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}let Slot::Waiting{receiver:value,..}=std::mem::replace(&mut *slot,Slot::Empty)else{unreachable!()};*slot=Slot::Awaiting(scope,None);*receiver=Some(value);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 🛑️ Signals the actor after the exact receiver has accepted cancellation.
    pub fn mark_cancel(&self, scope: PageScope, identity: C, dispatch: &VerifiedDispatch, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> where C: Copy {
        let before = effect.performed_work();
        let result = (|| {
            if !dispatch.permits_source(self.source, effect) { return Err(invalid()); }
            let Ok(mut slot) = self.slot.try_lock() else { return Ok(RetainedCloneProgress::default()); };
            let Slot::Awaiting(found, scan) = &mut *slot else { return Err(invalid()); };
            if *found != scope { return Err(invalid()); }
            if scan.is_some() { return Ok(RetainedCloneProgress::default()); }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Cancel<C>>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneProgress::default()); }
            if !effect.performed(1)? { return Err(invalid()); }
            *scan = Some(Cancel { identity, drained: false });
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🎯️ Borrows the exact operation's inline cancellation scan.
    pub fn actor_cancel_step<T>(&self, advance: impl FnOnce(&mut Cancel<C>) -> T) -> Option<T> {
        let mut slot = self.slot.try_lock().ok()?;
        let Slot::Awaiting(_,Some(scan)) = &mut *slot else { return None };
        Some(advance(scan))
    }

    /// 🔍️ Checks whether the worker published its exact marked receiver.
    pub fn cancel_marked(&self, scope: PageScope) -> Option<bool> {
        let slot = self.slot.try_lock().ok()?;
        match &*slot { Slot::Awaiting(found, scan) if *found == scope => Some(scan.is_some()), _ => None }
    }

    /// ✅️ The actor has released every marked request owner before the job abandons its signal.
    pub fn cancel_drained(&self, scope: PageScope) -> bool {
        self.slot.try_lock().is_ok_and(|slot| match &*slot {
            Slot::Awaiting(found, scan) if *found == scope => scan.as_ref().is_none_or(|scan| scan.drained),
            _ => false,
        })
    }

    /// 📬️ Accepts the exact durable reply before releasing the awaiting slot.
    pub fn finish(&self, scope: PageScope, reply: &[u8], dispatch: &VerifiedDispatch, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        if !super::reply::matches_reply(reply, scope.index, scope.digest) {
            return RetainedWorkOutcome { result: Err(invalid()), work: 0 };
        }
        self.retire_awaiting(scope, dispatch, effect)
    }

    /// ♻️ Returns a cancelled or faulted page slot after its original receiver has closed.
    pub fn abandon_awaiting(&self, scope: PageScope, dispatch: &VerifiedDispatch, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        self.retire_awaiting(scope, dispatch, effect)
    }

    fn retire_awaiting(&self, scope: PageScope, dispatch: &VerifiedDispatch, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let before = effect.performed_work();
        let result = (|| {
            if !dispatch.permits_source(self.source, effect) {
                return Err(invalid());
            }
            let Ok(mut slot) = self.slot.try_lock() else {
                return Ok(RetainedCloneProgress::default());
            };
            if !matches!(*slot, Slot::Awaiting(found,_) if found == scope) {
                return Err(invalid());
            }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<PageScope>() + std::mem::size_of::<Option<Cancel<C>>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 {
                return Ok(RetainedCloneProgress::default());
            }
            if !effect.performed(1)? {
                return Err(invalid());
            }
            *slot = Slot::Empty;
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

 pub fn reclaim_queued(&self,scope:PageScope,output:&mut Option<PageRequest>,dispatch:&VerifiedDispatch,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let before=effect.performed_work();let result=(||{if !dispatch.permits_source(self.source,effect)||output.is_some(){return Err(invalid())}let Ok(mut slot)=self.slot.try_lock()else{return Ok(Default::default())};let Slot::Queued(page)=&*slot else{return Ok(Default::default())};if page.scope!=scope{return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<PageRequest>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}let Slot::Queued(page)=std::mem::replace(&mut *slot,Slot::Empty)else{unreachable!()};*output=Some(page);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}

}

impl<R: Send + 'static,C: Send + 'static> crate::ArtifactReservedHostPort for PageExchange<R,C> {
    fn terminal_is_empty(&self) -> bool { PageExchange::terminal_is_empty(self) }
    fn release_allocation_bytes(&self) -> usize { Self::allocation_bytes() }
    fn bind_mounted_operation(&self, operation: semio_framework_job::Operation) -> Result<(), ValueError> {
        let mut mounted=self.mounted.try_lock().map_err(|_|invalid())?;
        if mounted.is_some(){return Err(invalid())}
        *mounted=Some(operation);Ok(())
    }
}

impl<R,C> PageExchange<R,C> {
    /// 📏️ Quotes the shared page exchange before the original constructor allocates it.
    pub fn allocation_bytes() -> usize {
        semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Self>()
    }
}
