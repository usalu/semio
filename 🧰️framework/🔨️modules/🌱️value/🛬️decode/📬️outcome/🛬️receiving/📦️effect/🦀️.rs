//! 🧳️ Typed receiving failures retain their child owner and every callback refusal together.
use crate::{ValueError,RetainedCloneProgress,OriginalReceivingPrimary};
use semio_framework_value_control_contract as control;
/// 📏️ Selects actual physical progress without erasing a child error.
pub trait NativeReceivingEffectError:crate::retirement::RetireOwned+Send+'static{fn receiving_progress(&self)->RetainedCloneProgress;
 /// 🔎️ Names the first typed cause this failure carries, so a boundary refusal never hides it.
 fn cause(&self)->Option<&ValueError>{None}}
impl NativeReceivingEffectError for OriginalReceivingPrimary{fn receiving_progress(&self)->RetainedCloneProgress{self.retained_progress()}fn cause(&self)->Option<&ValueError>{self.primary.as_ref().or(self.quote_refusal.as_ref()).or(self.allocation_refusal.as_ref()).or(self.work_refusal.as_ref()).or(self.work_overrun.as_ref()).or(self.receipt_refusal.as_ref())}}
impl NativeReceivingEffectError for ValueError{fn receiving_progress(&self)->RetainedCloneProgress{self.retained_progress()}fn cause(&self)->Option<&ValueError>{Some(self)}}
impl NativeReceivingEffectError for semio_framework_value_retirement::OriginalRetirementFailure{fn receiving_progress(&self)->RetainedCloneProgress{self.retained_progress()}fn cause(&self)->Option<&ValueError>{self.primary().or(self.work_refusal()).or(self.receipt_refusal()).or_else(||self.allocation_refusal().and_then(|refusal|refusal.owned())).or_else(||self.child().and_then(NativeReceivingEffectError::cause))}}
/// 🛂️ Borrows an original settled Post and its finished Work proof.
pub struct OriginalConstructionPostProof<'a> {
    status: control::OriginalConstructionAcceptStatus,
    action: control::OriginalConstructionActionIdentity,
    binding: control::OriginalWorkBindingIdentity,
    proof: &'a control::OriginalWorkActionProof,
}

impl<'a> OriginalConstructionPostProof<'a> {
    /// 🔍️ Checks the live original action and finished Work through the same two authorities.
    pub fn authenticate(
        loan: &control::OriginalConstructionLoan<'_>, action: &'a control::OriginalConstructionAction,
        work: &control::OriginalWorkBorrow<'_>, proof: &'a control::OriginalWorkActionProof,
    ) -> Result<Option<Self>, ValueError> {
        if action.phase() != control::OriginalConstructionPhase::Settled || !loan.validates_action(action)? {
            return Ok(None);
        }
        let Some(status) = action.recorded_accept_status() else { return Ok(None); };
        Self::verify_work(status, action.identity(), action.work_binding(), work, proof)
    }

    fn verify_work(
        status: control::OriginalConstructionAcceptStatus, action: control::OriginalConstructionActionIdentity,
        binding: control::OriginalWorkBindingIdentity, work: &control::OriginalWorkBorrow<'_>,
        proof: &'a control::OriginalWorkActionProof,
    ) -> Result<Option<Self>, ValueError> {
        if !proof.is_finished() || work.binding_identity()? != binding || !work.validates_finished(proof, proof.actual_work())? {
            return Ok(None);
        }
        Ok(Some(Self { status, action, binding, proof }))
    }

    pub fn status(&self) -> control::OriginalConstructionAcceptStatus { self.status }
    pub fn action_identity(&self) -> control::OriginalConstructionActionIdentity { self.action }
    pub fn work_binding(&self) -> control::OriginalWorkBindingIdentity { self.binding }
    pub fn work_action(&self) -> control::OriginalWorkActionIdentity { self.proof.action_identity() }
}

/// 🪪 Names the construction and Work of one physical Post before its callback settles.
#[derive(Clone, Copy)]
pub struct OriginalConstructionPostIdentity {
    action: control::OriginalConstructionActionIdentity,
    binding: control::OriginalWorkBindingIdentity,
    work: control::OriginalWorkActionIdentity,
}

impl OriginalConstructionPostIdentity {
    /// 🎟 Captures the exact original action carried by the funded physical turn.
    pub fn from_effect(effect: &control::RetainedAllocationEffect<'_>) -> Result<Self, ValueError> {
        Ok(Self {
            action: effect.construction_action().ok_or_else(|| ValueError::invariant("tracked Post requires its original construction action"))?,
            binding: control::OriginalWorkBindingIdentity::from_effect(effect),
            work: effect.work_identity().action_identity(),
        })
    }

    /// 🔒 Authenticates the original settled Post and its finished Work.
    pub fn accepts(self, proof: &OriginalConstructionPostProof<'_>) -> bool {
        self.action == proof.action_identity() && self.binding == proof.work_binding() && self.work == proof.work_action()
    }
}

/// 🧷️ Binds a producer invocation to the exact original construction and Work Post.
#[derive(Clone, Copy)]
pub struct OriginalEffectPostIdentity {
    post: OriginalConstructionPostIdentity,
    invocation: control::OriginalEffectInvocationIdentity,
}

impl OriginalEffectPostIdentity {
    /// 📍️ Captures both coordinates from the same actual producer effect.
    pub fn from_effect(effect: &control::RetainedAllocationEffect<'_>) -> Result<Self, ValueError> {
        let invocation = effect.invocation().ok_or_else(|| ValueError::invariant("tracked Post requires its original invocation"))?.identity();
        Ok(Self { post: OriginalConstructionPostIdentity::from_effect(effect)?, invocation })
    }

    /// ✅️ Admits only the accepted original Post for this same invocation.
    pub fn accepts(self, proof: &OriginalConstructionPostProof<'_>, invocation: control::OriginalEffectInvocationIdentity) -> bool {
        self.invocation == invocation && proof.status() == control::OriginalConstructionAcceptStatus::Accepted && self.post.accepts(proof)
    }

    /// 🧾️ Checks the accepted Post bound to the invocation captured by this owner.
    pub fn accepts_post(self, proof: &OriginalConstructionPostProof<'_>) -> bool {
        proof.status() == control::OriginalConstructionAcceptStatus::Accepted && self.post.accepts(proof)
    }
}

/// 🧾️ Borrows an original Post whose completion was published through its distinct payout.
pub struct OriginalConstructionPublishedProof<'a>(OriginalConstructionPostProof<'a>);

impl<'a> OriginalConstructionPublishedProof<'a> {
    /// 🔎️ Checks publication and authenticates both original authorities.
    pub fn authenticate(
        loan: &control::OriginalConstructionLoan<'_>, completion: &'a control::OriginalConstructionCompletion,
        work: &control::OriginalWorkBorrow<'_>, proof: &'a control::OriginalWorkActionProof,
    ) -> Result<Option<Self>, ValueError> {
        if !completion.is_published() || !loan.validates_completion(completion)? { return Ok(None); }
        let Some((status, (action, binding))) = completion.status().zip(completion.action_identity().zip(completion.work_binding())) else {
            return Ok(None);
        };
        Ok(OriginalConstructionPostProof::verify_work(status, action, binding, work, proof)?.map(Self))
    }

    pub fn post(&self) -> &OriginalConstructionPostProof<'a> { &self.0 }
    pub fn status(&self) -> control::OriginalConstructionAcceptStatus { self.0.status() }
    pub fn action_identity(&self) -> control::OriginalConstructionActionIdentity { self.0.action_identity() }
    pub fn work_binding(&self) -> control::OriginalWorkBindingIdentity { self.0.work_binding() }
    pub fn work_action(&self) -> control::OriginalWorkActionIdentity { self.0.work_action() }
}

/// ✅️ Restricts the authenticated published proof to accepted construction.
pub struct OriginalConstructionAcceptedProof<'a>(OriginalConstructionPublishedProof<'a>);

impl<'a> OriginalConstructionAcceptedProof<'a> {
    pub fn authenticate(
        loan: &control::OriginalConstructionLoan<'_>, completion: &'a control::OriginalConstructionCompletion,
        work: &control::OriginalWorkBorrow<'_>, proof: &'a control::OriginalWorkActionProof,
    ) -> Result<Option<Self>, ValueError> {
        if completion.status() != Some(control::OriginalConstructionAcceptStatus::Accepted) { return Ok(None); }
        Ok(OriginalConstructionPublishedProof::authenticate(loan, completion, work, proof)?.map(Self))
    }

    pub fn action_identity(&self) -> control::OriginalConstructionActionIdentity { self.0.action_identity() }
    pub fn work_binding(&self) -> control::OriginalWorkBindingIdentity { self.0.work_binding() }
    pub fn work_action(&self) -> control::OriginalWorkActionIdentity { self.0.work_action() }
}
/// 🧳️ Keeps the entire typed child error and each independently refused receiving callback.
#[derive(Debug)]
pub struct NativeReceivingEffectFailure<E:NativeReceivingEffectError>{pub child:Option<E>,pub producer_refusal:Option<ValueError>,pub work_refusal:Option<ValueError>,pub receiving:OriginalReceivingPrimary}
impl<E:NativeReceivingEffectError> From<ValueError> for NativeReceivingEffectFailure<E>{fn from(error:ValueError)->Self{Self{child:None,producer_refusal:None,work_refusal:None,receiving:error.into()}}}
impl<E:NativeReceivingEffectError> NativeReceivingEffectFailure<E>{pub fn retained_progress(&self)->RetainedCloneProgress{self.receiving.retained_progress()}}
impl<E:NativeReceivingEffectError> NativeReceivingEffectError for NativeReceivingEffectFailure<E>{fn receiving_progress(&self)->RetainedCloneProgress{self.retained_progress()}fn cause(&self)->Option<&ValueError>{self.child.as_ref().and_then(NativeReceivingEffectError::cause).or(self.producer_refusal.as_ref()).or(self.work_refusal.as_ref()).or_else(||self.receiving.cause())}}
impl<E:NativeReceivingEffectError> crate::retirement::RetireOwned for NativeReceivingEffectFailure<E>{
 fn retirement_ready(&self)->bool{crate::retirement::RetireOwned::retirement_ready(&self.child)&&crate::retirement::RetireOwned::retirement_ready(&self.producer_refusal)&&crate::retirement::RetireOwned::retirement_ready(&self.work_refusal)&&crate::retirement::RetireOwned::retirement_ready(&self.receiving)}
 type RetirementCursor=<(Option<E>,Option<ValueError>,Option<ValueError>,OriginalReceivingPrimary) as crate::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{crate::retirement::RetireOwned::retirement_seed((self.child,self.producer_refusal,self.work_refusal,self.receiving))}
 fn retirement_birth_bytes(&self)->Option<usize>{crate::retirement::RetireOwned::retirement_ready(self).then_some(size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{E::controlled_retirement_supported()}
}
