//! 🧭 Retained dispatch over the canonical XLSX mutation vocabulary.

use semio_framework_replication_mutation::Mutation;
use semio_framework_replication_retained::retained::{Done, Reply, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationPreparation};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use std::mem::size_of;

type Draft<'a, M> = RetainedCloneRef<'a, M>;
type Source<'a> = RetainedCloneRef<'a, XlsxSnapshot>;
type Patch<'a> = RetainedCloneRef<'a, XlsxDiff>;
type Close<'a, M> = RetainedMutationCloseContext<'a, M>;
type Identity = (u64, usize, usize, usize);

/// 🧭 A constant-work dispatch on the immutable mutation variant.
#[derive(Clone, Copy)]
pub enum XlsxPreparationRoute { Insertion, Replacement, Removal, ContentType, Relationship, Calculation }

/// 🪢 Associates the canonical mutation with each explicit retained preparation owner.
pub trait XlsxMutationDispatch: Mutation<XlsxSnapshot, Diff = XlsxDiff> + Send + Sync + Sized + 'static {
    type Insertion: RetainedMutationPreparation<XlsxSnapshot, Self>;
    type Replacement: RetainedMutationPreparation<XlsxSnapshot, Self>;
    type Removal: RetainedMutationPreparation<XlsxSnapshot, Self>;
    type ContentType: RetainedMutationPreparation<XlsxSnapshot, Self>;
    type Relationship: RetainedMutationPreparation<XlsxSnapshot, Self>;
    type Calculation: RetainedMutationPreparation<XlsxSnapshot, Self>;

    fn retained_route(&self) -> Result<XlsxPreparationRoute, ValueError>;
}

enum Active<M: XlsxMutationDispatch> {
    Insertion(M::Insertion),
    Replacement(M::Replacement),
    Removal(M::Removal),
    ContentType(M::ContentType),
    Relationship(M::Relationship),
    Calculation(M::Calculation),
}

#[derive(Clone, Copy)]
struct Binding { mutation: Identity, snapshot: Identity, issuer: OriginalSourceTurnIssuerIdentity }

macro_rules! active {
    ($owner:expr, $child:ident => $body:expr, $idle:expr) => {
        match $owner {
            Some(Active::Insertion($child)) => $body,
            Some(Active::Replacement($child)) => $body,
            Some(Active::Removal($child)) => $body,
            Some(Active::ContentType($child)) => $body,
            Some(Active::Relationship($child)) => $body,
            Some(Active::Calculation($child)) => $body,
            None => $idle,
        }
    };
}

/// 🔒 Retains one resident semantic owner through decision, inverse, and original retirement.
pub struct RoutedXlsxPreparation<M: XlsxMutationDispatch> {
    active: Option<Active<M>>,
    binding: Option<Binding>,
    closing: bool,
}

impl<M: XlsxMutationDispatch> RoutedXlsxPreparation<M> {
    fn birth_quote(route: XlsxPreparationRoute) -> Result<(RetirementDemand, u64), ValueError> {
        let work = match route {
            XlsxPreparationRoute::Insertion => M::Insertion::birth_work()?,
            XlsxPreparationRoute::Replacement => M::Replacement::birth_work()?,
            XlsxPreparationRoute::Removal => M::Removal::birth_work()?,
            XlsxPreparationRoute::ContentType => M::ContentType::birth_work()?,
            XlsxPreparationRoute::Relationship => M::Relationship::birth_work()?,
            XlsxPreparationRoute::Calculation => M::Calculation::birth_work()?,
        };
        let copy_bytes = size_of::<Option<Active<M>>>() + size_of::<Option<Binding>>();
        Ok((fixed(copy_bytes), work.checked_add(2).ok_or_else(fault)?))
    }

    fn check(&self, draft: Draft<'_, M>, source: Source<'_>) -> Result<(), ValueError> {
        if self.closing || self.binding.is_some_and(|binding| {
            binding.mutation != draft.reference_identity() || binding.snapshot != source.reference_identity()
        }) { return Err(fault()); }
        Ok(())
    }

    fn check_work(&self, effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
        let issuer = effect.work_source_turn().ok_or_else(fault)?.issuer();
        if self.binding.is_some_and(|binding| binding.issuer != issuer) { return Err(fault()); }
        Ok(issuer)
    }
}

impl<M: XlsxMutationDispatch> RetainedMutationPreparation<XlsxSnapshot, M> for RoutedXlsxPreparation<M> {
    fn new() -> Self { Self { active: None, binding: None, closing: false } }

    fn birth_work() -> Result<u64, ValueError> { Ok(1) }

    fn decision_demand(&self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64) -> Result<RetirementDemand, ValueError> {
        self.check(draft, source)?;
        active!(self.active.as_ref(), child => child.decision_demand(draft, source, body, work),
            Ok(Self::birth_quote(draft.get().retained_route()?)?.0))
    }

    fn decision_work_demand(&self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64) -> Result<u64, ValueError> {
        self.check(draft, source)?;
        let needed = active!(self.active.as_ref(), child => child.decision_work_demand(draft, source, body, work),
            Ok(Self::birth_quote(draft.get().retained_route()?)?.1))?;
        Ok(if needed <= work { needed } else { 0 })
    }

    fn decision_item_demand(&self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64) -> Result<usize, ValueError> {
        self.check(draft, source)?;
        active!(self.active.as_ref(), child => child.decision_item_demand(draft, source, body, work),
            Ok(usize::from(Self::birth_quote(draft.get().retained_route()?)?.1 <= work)))
    }

    fn decide_reply<'r>(&mut self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        self.check(draft, source)?;
        let issuer = self.check_work(effect)?;
        if self.active.is_some() {
            return active!(self.active.as_mut(), child => child.decide_reply(draft, source, body, work, effect, reply, recover), Err(fault()));
        }
        if recover { return Err(fault()); }
        let route = draft.get().retained_route()?;
        let (demand, needed) = Self::birth_quote(route)?;
        if needed > work || !granted(effect, demand, needed)? { return Ok(reply.complete(Ok(pending()))); }
        if !effect.performed(needed)? { return Err(fault()); }
        self.active = Some(match route {
            XlsxPreparationRoute::Insertion => Active::Insertion(M::Insertion::new()),
            XlsxPreparationRoute::Replacement => Active::Replacement(M::Replacement::new()),
            XlsxPreparationRoute::Removal => Active::Removal(M::Removal::new()),
            XlsxPreparationRoute::ContentType => Active::ContentType(M::ContentType::new()),
            XlsxPreparationRoute::Relationship => Active::Relationship(M::Relationship::new()),
            XlsxPreparationRoute::Calculation => Active::Calculation(M::Calculation::new()),
        });
        self.binding = Some(Binding { mutation: draft.reference_identity(), snapshot: source.reference_identity(), issuer });
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(mark(demand)))))
    }

    fn take_decision(&mut self) -> RetainedMutationDecision<XlsxDiff> {
        assert!(!self.closing);
        active!(self.active.as_mut(), child => child.take_decision(), panic!("XLSX preparation has no decision owner"))
    }

    fn inverse_demand(&self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64) -> Result<RetirementDemand, ValueError> {
        self.check(draft, source)?;
        active!(self.active.as_ref(), child => child.inverse_demand(draft, source, diff, body, work), Err(fault()))
    }

    fn inverse_work_demand(&self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64) -> Result<u64, ValueError> {
        self.check(draft, source)?;
        active!(self.active.as_ref(), child => child.inverse_work_demand(draft, source, diff, body, work), Err(fault()))
    }

    fn inverse_item_demand(&self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64) -> Result<usize, ValueError> {
        self.check(draft, source)?;
        active!(self.active.as_ref(), child => child.inverse_item_demand(draft, source, diff, body, work), Err(fault()))
    }

    fn inverse_reply<'r>(&mut self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        self.check(draft, source)?;
        self.check_work(effect)?;
        active!(self.active.as_mut(), child => child.inverse_reply(draft, source, diff, body, work, effect, reply, recover), Err(fault()))
    }

    fn take_inverse(&mut self) -> Vec<M> {
        assert!(!self.closing);
        active!(self.active.as_mut(), child => child.take_inverse(), panic!("XLSX preparation has no inverse owner"))
    }

    fn begin_close(&mut self) {
        active!(self.active.as_mut(), child => child.begin_close(), ());
        self.closing = true;
    }

    fn close_started(&self) -> bool { self.closing }

    fn begin_close_demand(&self) -> RetirementDemand {
        if self.closing { return Default::default(); }
        let own = fixed(size_of::<bool>());
        active!(self.active.as_ref(), owner => if owner.close_started() { own } else { owner.begin_close_demand() }, own)
    }

    fn begin_close_work_demand(&self) -> u64 {
        if self.closing { return 0; }
        active!(self.active.as_ref(), child => if child.close_started() { 1 } else { child.begin_close_work_demand() }, 1)
    }

    fn begin_close_paid(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let start = effect.performed_work();
        let result = (|| {
            if self.closing { return Ok(Default::default()); }
            if self.active.is_some() { self.check_work(effect)?; }
            let demand = self.begin_close_demand();
            if !granted(effect, demand, self.begin_close_work_demand())? { return Ok(Default::default()); }
            if !active!(self.active.as_ref(), child => child.close_started(), true) {
                let child = active!(self.active.as_mut(), child => child.begin_close_paid(effect), unreachable!());
                if child.work != effect.performed_work() - start { return Err(fault()); }
                return child.result;
            }
            if !effect.performed(1)? { return Ok(Default::default()); }
            self.closing = true;
            Ok(mark(demand))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    fn close_demand(&self, context: Close<'_, M>, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(fault()); }
        active!(self.active.as_ref(), child => child.close_demand(context, body), Ok(Default::default()))
    }

    fn close_work_demand(&self, context: Close<'_, M>, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(fault()); }
        active!(self.active.as_ref(), child => child.close_work_demand(context, body), Ok(0))
    }

    fn requires_original_birth(&self) -> bool {
        self.closing && active!(self.active.as_ref(), child => child.requires_original_birth(), false)
    }

    fn requires_original_control(&self) -> bool {
        self.closing && active!(self.active.as_ref(), child => child.requires_original_control(), false)
    }

    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.requires_original_birth() {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 });
        }
        active!(self.active.as_mut(), child => child.close_original_birth_step(original, grant), unreachable!())
    }

    fn close_reply<'r>(&mut self, context: Close<'_, M>, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool) -> Result<Done<'r>, ValueError> {
        if !self.closing { return Err(fault()); }
        if self.active.is_some() { self.check_work(effect)?; }
        active!(self.active.as_mut(), child => child.close_reply(context, original, body, effect, reply, recover),
            if recover || original.is_some() { Err(fault()) } else { Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default())))) })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && active!(self.active.as_ref(), child => child.terminal_is_empty(), true)
    }
}

fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn mark(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("XLSX retained route or original Store authority changed") }
