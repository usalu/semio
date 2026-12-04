//! 🧾️ Original-bound prior revision for retained array-creation inverse planning.
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedCloneRef,RetainedCloneStep,RetainedCloneProgress,retained_clone_grant_admits};
use semio_os_kernel::RetainedFieldPreparation;
use std::mem::size_of;

type Identity=(u64,usize,usize,usize);
type Reply<'a>=OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>;
type Done<'a>=OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>;

/// 🧷️ Copies the authored prior revision under the original semantic owner's two source leases.
pub struct ArrayInverseRevision {
    mutation:Option<Identity>,
    original:Option<Identity>,
    field:RetainedFieldPreparation<String>,
    closing:bool,
}
impl Default for ArrayInverseRevision {
    fn default()->Self { Self { mutation:None,original:None,field:Default::default(),closing:false } }
}
impl ArrayInverseRevision {
    pub fn birth_work()->Result<u64,ValueError> {
        RetainedFieldPreparation::<String>::embedded_birth_work()?.checked_add(3).ok_or_else(||ValueError::invariant("array inverse revision birth overflow"))
    }
    fn revision<'a>(mutation:RetainedCloneRef<'a,XlsxMutation>)->Result<RetainedCloneRef<'a,String>,ValueError> {
        if !matches!(mutation.get(),XlsxMutation::CreateArrayFormula(_)){return Err(ValueError::invariant("array inverse revision requires creation"))}
        Ok(mutation.project(0,|mutation|match mutation { XlsxMutation::CreateArrayFormula(create)=>&create.worksheet.revision,_=>unreachable!() }))
    }
    fn validate(&self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>)->Result<(),ValueError> {
        if self.closing { return Err(ValueError::invariant("array inverse revision is closing")); }
        Self::revision(mutation)?;
        if self.mutation.is_some_and(|id|id!=mutation.reference_identity()) || self.original.is_some_and(|id|id!=original.reference_identity()) {
            return Err(ValueError::invariant("array inverse revision changed original sources"));
        }
        Ok(())
    }
    /// 📏️ Quotes the identity binding or the next actual revision clone action.
    pub fn demand(&self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,max:u64)->Result<RetirementDemand,ValueError> {
        self.validate(mutation,original)?;
        if self.mutation.is_none() { return Ok(RetirementDemand{copy_bytes:2*size_of::<Option<Identity>>(),depth:1,..Default::default()}); }
        self.field.demand(Self::revision(mutation)?,body,max)
    }
    pub fn work_demand(&self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,max:u64)->Result<u64,ValueError> {
        self.validate(mutation,original)?;
        if max==0 { return Ok(0); }
        if self.mutation.is_none() { Ok(1) } else { self.field.advance_work_demand(Self::revision(mutation)?,body,max) }
    }
    /// 📥️ Binds source identities before forwarding the exact original revision to its clone owner.
    pub fn advance_into<'r>(&mut self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> {
        let demand=self.demand(mutation,original,body,max)?;
        let work=self.work_demand(mutation,original,body,max)?;
        if work==0 || effect.remaining_work_units()?<work || !retained_clone_grant_admits(effect.grant(),demand) { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if self.mutation.is_none() {
            let invocation=effect.invocation().ok_or_else(||ValueError::invariant("array inverse revision lacks original invocation"))?;
            if invocation.mode()!=semio_framework_value::retained_clone::OriginalEffectCallbackMode::Receive || invocation.source_turn().is_none() || invocation.source_turn()!=effect.work_source_turn() { return Err(ValueError::invariant("array inverse revision lacks original Source")); }
            if !effect.performed(1)? { return Err(ValueError::invariant("array inverse revision exceeded Work")); }
            self.mutation=Some(mutation.reference_identity());
            self.original=Some(original.reference_identity());
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))));
        }
        self.field.advance_into(Self::revision(mutation)?,body,max,effect,reply)
    }
    pub fn recover_advance_into<'r>(&mut self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> {
        self.validate(mutation,original)?;
        self.field.recover_advance_into(Self::revision(mutation)?,body,max,effect,reply)
    }
    pub fn ready(&self)->bool { self.field.value().is_some() && !self.closing }
    pub fn take_demand(&self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>)->Result<RetirementDemand,ValueError> {
        self.validate(mutation,original)?;
        if self.mutation.is_none() { return Err(ValueError::invariant("array inverse revision has no original binding")); }
        self.field.exchange_demand()
    }
    pub fn take_into<'r>(&mut self,mutation:RetainedCloneRef<'_,XlsxMutation>,original:RetainedCloneRef<'_,XlsxSnapshot>,output:&mut Option<String>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> {
        self.take_demand(mutation,original)?;
        self.field.take_into(output,effect,reply)
    }
    pub fn begin_close_demand(&self)->RetirementDemand { let mut d=self.field.begin_close_demand(); if !self.closing { d.copy_bytes=d.copy_bytes.saturating_add(size_of::<bool>()); } d }
    pub fn begin_close_work_demand(&self)->u64 { self.field.begin_close_work_demand() }
    pub fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError> {
        let d=self.begin_close_demand();
        if !retained_clone_grant_admits(effect.grant(),d) { return RetainedWorkOutcome{result:Ok(Default::default()),work:0}; }
        let mut result=self.field.begin_close_paid(effect);
        if result.result.is_ok() && self.field.close_started() && !self.closing {
            self.closing=true;
            if let Ok(progress)=&mut result.result { progress.copied_bytes+=size_of::<bool>(); }
        }
        result
    }
    pub fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError> {
        if !self.closing { return Err(ValueError::invariant("array inverse revision has not begun closure")); }
        if self.field.terminal_is_empty() { return Ok(if self.mutation.is_some() || self.original.is_some() { RetirementDemand{copy_bytes:2*size_of::<Option<Identity>>(),depth:1,..Default::default()} } else { Default::default() }); }
        self.field.close_demand(body)
    }
    pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError> {
        self.close_demand(body)?;
        if self.field.terminal_is_empty() { Ok(u64::from(self.mutation.is_some() || self.original.is_some())) } else { self.field.close_work_demand(body) }
    }
    pub fn requires_original_birth(&self)->bool { self.field.requires_original_birth() }
    pub fn requires_original_control(&self)->bool { self.field.requires_original_control() }
    pub fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:semio_framework_value::RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll { self.field.close_original_birth_step(original,grant) }
    pub fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> {
        let demand=self.close_demand(body)?;
        if self.field.terminal_is_empty() {
            if self.mutation.is_none() && self.original.is_none() { return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))); }
            if effect.remaining_work_units()?<1 || !retained_clone_grant_admits(effect.grant(),demand) { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
            if !effect.performed(1)? { return Err(ValueError::invariant("array inverse source closure exceeded Work")); }
            self.mutation=None;self.original=None;
            return Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))));
        }
        self.field.close_into(body,effect,reply)
    }
    pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.field.recover_close_into(body,effect,reply) }
    pub fn close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.field.close_original_into(original,body,effect,reply) }
    pub fn recover_close_original_into<'r>(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Result<Done<'r>,ValueError> { self.field.recover_close_original_into(original,body,effect,reply) }
    pub fn terminal_is_empty(&self)->bool { self.closing && self.mutation.is_none() && self.original.is_none() && self.field.terminal_is_empty() }
}
