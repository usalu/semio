//! 🛤️ The retirement cursor contract: every owner retires through exclusive, funded, resumable steps.

use crate::retained_clone::RetainedCloneGrant;

/// ❄️ The most bytes one cold close step may quote: one page, the smallest turn any caller funds. The choice between cold and ladder depends on the owner alone, never on a body or grant, so every quote and its step agree; a larger value retires through its ladder.
pub const COLD_RELEASE_CEILING_BYTES:usize=65_536;

pub enum RetirementStep {
    Pending(u128),
    Progress(crate::retained_clone::RetainedCloneProgress,u128),
    Child(Box<dyn RetirementCursor>),
    ChildProgress(Box<dyn RetirementCursor>,crate::retained_clone::RetainedCloneProgress,u128),
    Bytes(usize),
    ProcessedBytes(usize),
    Advanced,
    Failure(crate::OriginalRetirementFailure,u128),
    Complete(u128),
    BudgetExhausted,
}

impl RetirementStep {
    /// ⏱️ Reads explicit child work or the intrinsic bounded action, never a physical currency.
    pub fn work(&self)->u128{match self{Self::Pending(work)|Self::Progress(_,work)|Self::ChildProgress(_,_,work)|Self::Failure(_,work)|Self::Complete(work)=>*work,Self::BudgetExhausted=>0,Self::Child(_)|Self::Bytes(_)|Self::ProcessedBytes(_)|Self::Advanced=>1}}
}

/// 🧳️ Transfers exclusive retirement custody across threads; shared access belongs to an explicit owner gate.
pub trait RetirementCursor: Send {
    /// 📥️ Records the actual ordinary child reply in its caller-owned slot before return.
    fn close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,_reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,std::any::type_name::<Self>()))}
    /// 🔁️ Recovers only the existing original invocation without replaying a child.
    fn recover_close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,_reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement owner has no borrowed close recovery"))}
    /// 🧵️ Lends the same original controller into the actual child reply producer.
    fn close_original_into<'reply>(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{if self.requires_original_control(){return Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement owner has no borrowed original close producer"))}self.close_into(body,effect,reply)}
    /// 🪡️ Recovers the original-controller child under its unchanged invocation.
    fn recover_close_original_into<'reply>(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{if self.requires_original_control(){return Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement owner has no borrowed original close recovery"))}self.recover_close_into(body,effect,reply)}

    /// 👶️ Selects an owned original birth before any ordinary receiving effect opens.
    fn requires_original_birth(&self)->bool{false}
    fn close_original_birth_step(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,_grant:RetainedCloneGrant)->RetirementStep{RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement cursor has no selected original birth").into(),0)}
    /// 🪪️ Reports whether the selected child must retain its original decoder loan.
    fn requires_original_control(&self)->bool{false}
    /// 🧷️ Forwards the same original control only when this cursor implements that authority.
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,_control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{let _grant=effect.grant();RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement cursor lacks original controlled closure").into(),0)}
    /// 🧵️ Forwards the same original decoder loan without creating another authority.
    fn close_original_step(&mut self,_original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{let _grant=effect.grant();RetirementStep::Failure(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"retirement cursor lacks original closure").into(),0)}
    /// ⛽️ Quotes the selected original closure action before its effects.
    fn next_computational_work(&self,_body:usize)->Result<u64,crate::ValueError>{Ok(u64::from(!self.terminal_is_empty()))}
    /// 🎟️ Borrows one original next-action quote without recursively re-querying individual currencies.
    fn next_demand(&self, maximum_body_bytes: usize) -> Result<crate::RetirementDemand, crate::ValueError> {
        Ok(crate::RetirementDemand { copy_bytes: self.next_selected_work_byte_demand(maximum_body_bytes)?, capacity_bytes: self.next_birth_bytes(maximum_body_bytes).unwrap_or(0), release_bytes: self.next_close_byte_demand().unwrap_or(0), depth: self.next_depth_demand()? })
    }

    fn terminal_is_empty(&self) -> bool;
    /// 🔗️ Most work one advance may spend when its leading fields are cold and funded one by one; the admission quote stays [`RetirementCursor::next_computational_work`], so a one-unit wallet still progresses.
    fn chain_work_ceiling(&self,body:usize)->Result<u64,crate::ValueError>{self.next_computational_work(body)}
    /// ❄️ Retires this cursor's leading cold fields at once, each quoted and funded from what the effect has not yet spent; `None` when the next field is warm, unfunded or unsupported here.
    fn retire_cold_run(&mut self,_effect:&mut crate::RetainedAllocationEffect<'_>)->Option<Result<(crate::RetainedCloneProgress,u128),crate::OriginalRetirementFailure>>{None}
    /// 🪆️ Admits the next structural cursor slot before a typed owner can return it.
    fn next_depth_demand(&self) -> Result<usize, crate::ValueError> { Ok(usize::from(!self.terminal_is_empty())) }
    fn next_close_byte_demand(&self) -> Option<usize> {
        None
    }
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError> {Ok(0)}
    /// 🎯️ Quotes payload work for the same event selected by the incoming body grant.
    fn next_selected_work_byte_demand(&self,_maximum_body_bytes:usize)->Result<usize,crate::ValueError> {self.next_work_byte_demand()}
    /// 💼️ Declares a separately funded child when a complete inline item exceeds this work grant.
    fn allows_admitted_narrow_work(&self) -> bool { false }
    fn next_birth_bytes(&self, _maximum_bytes: usize) -> Option<usize> { None }
    fn terminal_release_bytes(&self) -> Option<usize> { None }
}

/// 📦️ A boxed cursor retires exactly as the cursor it owns.
impl RetirementCursor for Box<dyn RetirementCursor> {
    fn requires_original_birth(&self)->bool{(**self).requires_original_birth()}
    fn close_original_birth_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->RetirementStep{(**self).close_original_birth_step(original,grant)}
    fn requires_original_control(&self)->bool{(**self).requires_original_control()}
    fn close_step_controlled(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,control:&mut dyn crate::OriginalRetirementControl)->RetirementStep{(**self).close_step_controlled(body,effect,control)}
    fn close_original_step(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->RetirementStep{(**self).close_original_step(original,body,effect)}
    fn next_computational_work(&self,body:usize)->Result<u64,crate::ValueError>{(**self).next_computational_work(body)}
    fn chain_work_ceiling(&self,body:usize)->Result<u64,crate::ValueError>{(**self).chain_work_ceiling(body)}
    fn retire_cold_run(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->Option<Result<(crate::RetainedCloneProgress,u128),crate::OriginalRetirementFailure>>{(**self).retire_cold_run(effect)}
    fn next_demand(&self,maximum_body_bytes:usize)->Result<crate::RetirementDemand,crate::ValueError>{(**self).next_demand(maximum_body_bytes)}
    fn close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).close_into(body,effect,reply)}
    fn recover_close_into<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).recover_close_into(body,effect,reply)}
    fn close_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).close_original_into(original,body,effect,reply)}
    fn recover_close_original_into<'reply>(&mut self,original:&mut semio_framework_value_retirement_contract::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'reply,RetirementStep,crate::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'reply,RetirementStep,crate::OriginalRetirementFailure>,crate::ValueError>{(**self).recover_close_original_into(original,body,effect,reply)}
    fn terminal_is_empty(&self)->bool{(**self).terminal_is_empty()}
    fn next_depth_demand(&self)->Result<usize,crate::ValueError>{(**self).next_depth_demand()}
    fn next_close_byte_demand(&self)->Option<usize>{(**self).next_close_byte_demand()}
    fn next_work_byte_demand(&self)->Result<usize,crate::ValueError>{(**self).next_work_byte_demand()}
    fn next_selected_work_byte_demand(&self,maximum_body_bytes:usize)->Result<usize,crate::ValueError>{(**self).next_selected_work_byte_demand(maximum_body_bytes)}
    fn allows_admitted_narrow_work(&self)->bool{(**self).allows_admitted_narrow_work()}
    fn next_birth_bytes(&self,maximum_bytes:usize)->Option<usize>{(**self).next_birth_bytes(maximum_bytes)}
    fn terminal_release_bytes(&self)->Option<usize>{(**self).terminal_release_bytes()}
}

