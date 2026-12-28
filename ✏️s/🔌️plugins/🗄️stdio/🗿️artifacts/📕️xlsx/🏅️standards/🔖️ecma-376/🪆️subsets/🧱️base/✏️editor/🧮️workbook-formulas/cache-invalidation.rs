//! 🧱 Paid construction of a source-bound XML cache invalidation leaf.
use super::cache_fragments::{CacheFragmentPositions, CacheFragmentWork};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneClose, retained_clone_grant_admits}};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttributesDiff, XmlChildrenDiff, XmlElementDiff}, snapshot::XmlNode};
use std::mem::size_of;

/// 🎛️ The caller decides whether the authored cell type belongs to the invalidated cache.
#[derive(Clone, Copy)]
pub struct CacheInvalidationPolicy { pub remove_type: bool }

/// 🧱 Owns every partial leaf allocation until paid transfer or retirement.
pub struct CacheInvalidationBuilder<'s, 'a, 'b, 'c, 'd> {
    source: &'s CacheFragmentWork<'a, 'b, 'c, 'd>,
    issuer: OriginalSourceTurnIssuerIdentity,
    positions: CacheFragmentPositions,
    remove_type: bool,
    stage: u8,
    attr: usize,
    offset: usize,
    scan: usize,
    order: Option<Vec<String>>,
    removed: Option<Vec<String>>,
    children: Option<Vec<usize>>,
    text: Option<String>,
    failed: bool,
    closing: bool,
    retirement: RetainedCloneClose,
}
impl Drop for CacheInvalidationBuilder<'_, '_, '_, '_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.order.is_none() && self.removed.is_none() && self.children.is_none() && self.text.is_none() && self.retirement.is_empty(), "cache invalidation leaf requires paid transfer or retirement"); }
}
impl<'s, 'a, 'b, 'c, 'd> CacheInvalidationBuilder<'s, 'a, 'b, 'c, 'd> {
    /// 📏 Quotes source-bound frame admission and terminal return.
    pub fn custody_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>()) }
    /// 🎟️ Binds a completed locator and caller policy without copying the source cell.
    pub fn receive(source: &'s CacheFragmentWork<'a, 'b, 'c, 'd>, policy: CacheInvalidationPolicy, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        let positions = source.positions(cx)?.ok_or_else(fault)?;
        let remove_type = policy.remove_type && positions.type_attribute.is_some();
        let demand = Self::custody_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?;
        if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand, 0);
            if source.positions(cx).map_err(|error| error.with_retained_progress(mark))? != Some(positions) { return Err(fault().with_retained_progress(mark)); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
            *output = Some(Self { source, issuer, positions, remove_type, stage: 0, attr: 0, offset: 0, scan: 0, order: None, removed: None, children: None, text: None, failed: false, closing: false, retirement: RetainedCloneClose::default() });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_some())
    }
    fn check(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.failed || self.closing || self.source.positions(cx)? != Some(self.positions) { return Err(fault()); }
        Ok(())
    }
    fn issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
        Ok(())
    }
    /// ✅ Whether the complete leaf can be handed to its next owner.
    pub fn ready(&self) -> bool { self.stage == 7 && !self.failed && !self.closing }
    /// 📐 Quotes one vector allocation, string allocation, character copy or transfer.
    pub fn demand(&self, cx: &StepContext<'_>) -> Result<RetirementDemand, ValueError> {
        self.check(cx)?;
        let XmlNode::Element { attrs, .. } = self.source.source_cell(cx)? else { return Err(fault()); };
        let mut demand = match self.stage {
            0 if self.remove_type => Ok(RetirementDemand { capacity_bytes: attrs.len().checked_sub(1).and_then(|n| n.checked_mul(size_of::<String>())).ok_or_else(fault)?, ..fixed(size_of::<Option<Vec<String>>>()) }),
            0 => Ok(fixed(size_of::<u8>())),
            1 => Ok(fixed(size_of::<usize>() + size_of::<u8>())),
            2 => {
                let name = &attrs.get(self.attr).ok_or_else(fault)?.name;
                let bytes = name.get(self.offset..).ok_or_else(fault)?.chars().next().map_or(0, char::len_utf8);
                Ok(fixed(size_of::<String>() + size_of::<usize>() + bytes))
            }
            3 => Ok(fixed(size_of::<Option<String>>() + size_of::<String>() + size_of::<usize>())),
            4 if self.remove_type => Ok(RetirementDemand { capacity_bytes: size_of::<String>(), ..fixed(size_of::<Option<Vec<String>>>()) }),
            4 => Ok(fixed(size_of::<u8>())),
            5 => Ok(RetirementDemand { capacity_bytes: 1, ..fixed(size_of::<String>() + size_of::<u8>()) }),
            6 if self.positions.value.or(self.positions.inline).is_some() => Ok(RetirementDemand { capacity_bytes: size_of::<usize>(), ..fixed(size_of::<Option<Vec<usize>>>() + size_of::<usize>()) }),
            6 => Ok(fixed(size_of::<u8>())),
            7 => Ok(Self::take_demand()),
            8 => Ok(fixed(2 * size_of::<usize>() + 1)),
            9 => Ok(RetirementDemand { capacity_bytes: attrs.get(self.attr).ok_or_else(fault)?.name.len(), ..fixed(size_of::<Option<String>>() + size_of::<usize>()) }),
            _ => Err(fault()),
        }?;
        demand.copy_bytes = demand.copy_bytes.checked_add(2 * size_of::<Self>()).ok_or_else(fault)?;
        Ok(demand)
    }
    /// ⏭️ Performs one paid leaf-construction action.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.check(cx)?;
        if self.ready() { return Ok(true); }
        let demand = self.demand(cx)?;
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?;
        if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            self.issuer(effect)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand, 0);
            self.check(cx).map_err(|error| error.with_retained_progress(mark))?;
            let XmlNode::Element { attrs, .. } = self.source.source_cell(cx).map_err(|error| error.with_retained_progress(mark))? else { return Err(fault().with_retained_progress(mark)); };
            let mut capacity = 0;
            match self.stage {
                0 if self.remove_type => {
                    *effect.actual() = Some(0); let mut value = Vec::<String>::new(); let ok = value.try_reserve_exact(attrs.len() - 1).is_ok(); capacity = value.capacity() * size_of::<String>(); self.order = Some(value); *effect.actual() = Some(capacity);
                    if !ok || capacity != demand.capacity_bytes { self.failed = true; return Err(allocation(progress(demand, capacity))); }
                    self.stage = 1;
                }
                0 => self.stage = 4,
                1 if self.attr == attrs.len() => self.stage = 4,
                1 if Some(self.attr) == self.positions.type_attribute => self.attr += 1,
                1 => { self.scan = 0; self.offset = 0; self.stage = 8; }
                8 if self.scan == self.attr => { self.offset = 0; self.stage = 9; }
                8 => {
                    let name = &attrs[self.attr].name;
                    let prior = &attrs[self.scan].name;
                    if name.len() != prior.len() || self.offset < name.len() && name.as_bytes()[self.offset] != prior.as_bytes()[self.offset] { self.scan += 1; self.offset = 0; }
                    else if self.offset == name.len() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "duplicate XML attribute identity").with_retained_progress(mark)); }
                    else { self.offset += 1; }
                }
                9 => {
                    *effect.actual() = Some(0); let mut value = String::new(); let ok = value.try_reserve_exact(attrs[self.attr].name.len()).is_ok(); capacity = value.capacity(); self.text = Some(value); *effect.actual() = Some(capacity);
                    if !ok || capacity != demand.capacity_bytes { self.failed = true; return Err(allocation(progress(demand, capacity))); }
                    self.offset = 0; self.stage = 2;
                }
                2 => {
                    let name = &attrs[self.attr].name;
                    if let Some(character) = name.get(self.offset..).ok_or_else(fault)?.chars().next() { self.text.as_mut().ok_or_else(fault)?.push(character); self.offset += character.len_utf8(); }
                    if self.offset == name.len() { self.stage = 3; }
                }
                3 => { self.order.as_mut().ok_or_else(fault)?.push(self.text.take().ok_or_else(fault)?); self.attr += 1; self.stage = 1; }
                4 if self.remove_type => {
                    *effect.actual() = Some(0); let mut value = Vec::<String>::new(); let ok = value.try_reserve_exact(1).is_ok(); capacity = value.capacity() * size_of::<String>(); self.removed = Some(value); *effect.actual() = Some(capacity);
                    if !ok || capacity != demand.capacity_bytes { self.failed = true; return Err(allocation(progress(demand, capacity))); }
                    self.stage = 5;
                }
                4 => self.stage = 6,
                5 => {
                    *effect.actual() = Some(0); let mut value = String::new(); let ok = value.try_reserve_exact(1).is_ok(); capacity = value.capacity(); self.text = Some(value); *effect.actual() = Some(capacity);
                    if !ok || capacity != demand.capacity_bytes { self.failed = true; return Err(allocation(progress(demand, capacity))); }
                    self.text.as_mut().expect("type text retained").push('t');
                    self.removed.as_mut().ok_or_else(fault)?.push(self.text.take().ok_or_else(fault)?); self.stage = 6;
                }
                6 => {
                    if let Some(path) = self.positions.value.or(self.positions.inline) {
                        *effect.actual() = Some(0); let mut value = Vec::<usize>::new(); let ok = value.try_reserve_exact(1).is_ok(); capacity = value.capacity() * size_of::<usize>(); self.children = Some(value); *effect.actual() = Some(capacity);
                        if !ok || capacity != demand.capacity_bytes { self.failed = true; return Err(allocation(progress(demand, capacity))); }
                        self.children.as_mut().expect("children retained").push(path[3]);
                    }
                    self.stage = 7;
                }
                _ => return Err(fault().with_retained_progress(mark)),
            }
            Ok(RetainedCloneStep::Complete(progress(demand, capacity)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(self.ready())
    }
    /// 📏 Quotes movement of the assembled leaf and its owner.
    pub fn take_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<XmlElementDiff>>()) }
    /// 📤 Transfers the leaf, which is empty for a no-op; caller owns inverse capture and retirement.
    pub fn take(owner: &mut Option<Self>, output: &mut Option<XmlElementDiff>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let current = owner.as_ref().ok_or_else(fault)?; current.check(cx)?;
        if !current.ready() || output.is_some() { return Err(fault().into()); }
        let demand = Self::take_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?;
        if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand, 0);
            let current = owner.as_ref().ok_or_else(|| fault().with_retained_progress(mark))?;
            current.issuer(effect).map_err(|error| error.with_retained_progress(mark))?;
            current.check(cx).map_err(|error| error.with_retained_progress(mark))?;
            let mut current = owner.take().expect("leaf checked");
            let attributes = if current.remove_type { Some(XmlAttributesDiff { order: current.order.take().expect("order ready"), removed: current.removed.take().expect("removal ready"), ..Default::default() }) } else { None };
            let children = current.children.take().map(|removed| XmlChildrenDiff { removed, ..Default::default() });
            *output = Some(XmlElementDiff { attributes, children, ..Default::default() });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_some())
    }
    /// 🛑 Starts retirement after checking the original retirement issuer.
    pub fn begin_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; self.source.retirement_read(cx)?;
        if !cx.original_retirement_active() { return Err(fault().into()); }
        if self.closing { return Ok(true); }
        let demand = fixed(size_of::<bool>());
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            self.issuer(effect)?; if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand, 0)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(self.closing)
    }
    /// 📏 Quotes the next partial allocation retirement or frame handback.
    pub fn close_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        if !self.retirement.is_empty() { return Ok((self.retirement.demands(body)?, self.retirement.close_work_demand(body)?)); }
        macro_rules! quote { ($field:ident, $ty:ty) => { if self.$field.is_some() { return Ok((self.retirement.next_owner_demands::<$ty>(true, &None, body)?, self.retirement.next_owner_work::<$ty>(true, &None, body)?)); } }; }
        quote!(text, String); quote!(order, Vec<String>); quote!(removed, Vec<String>); quote!(children, Vec<usize>);
        Ok((Self::custody_demand(), 1))
    }
    /// 👶 Reports whether the selected retirement needs an original birth loan.
    pub fn close_requires_original_birth(&self) -> bool { self.retirement.requires_original_birth() }
    /// 🪪 Reports whether the selected retirement needs original control.
    pub fn close_requires_original_control(&self) -> bool { self.retirement.requires_original_control() }
    /// 👶 Advances original retirement birth.
    pub fn close_original_birth(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, grant: semio_framework_value::RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.closing || !self.retirement.requires_original_birth() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        partial(self.retirement.step_original_birth(original, grant))
    }
    /// 🪪 Advances retirement with the original control loan.
    pub fn close_original(&mut self, original: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing || !self.retirement.requires_original_control() || self.issuer(effect).is_err() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 }); }
        partial(self.retirement.step_original(original, body, effect))
    }
    /// ♻️ Retires one owned value or the empty frame under the original effect.
    pub fn close(owner: &mut Option<Self>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        let before = effect.performed_work(); let mut child_work = 0;
        let result = (|| -> Result<Option<RetainedCloneStep>, ValueError> {
            let current = owner.as_mut().ok_or_else(fault)?; current.issuer(effect)?;
            let (demand, work) = current.close_demand(body)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
            if !current.retirement.is_empty() { return Ok(None); }
            macro_rules! retire { ($field:ident) => { if current.$field.is_some() { let turn = current.retirement.begin_granted(&mut current.$field, effect); child_work = turn.work; return turn.result; } }; }
            retire!(text); retire!(order); retire!(removed); retire!(children);
            if !effect.performed(1)? { return Ok(Some(RetainedCloneStep::Progress(Default::default()))); }
            *owner = None; Ok(Some(RetainedCloneStep::Complete(progress(demand, 0))))
        })();
        match result {
            Ok(None) => partial(owner.as_mut().expect("retirement owner retained").retirement.step_granted(body, effect)),
            Ok(Some(step)) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(step), work: (effect.performed_work() - before).max(child_work) }),
            Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: (effect.performed_work() - before).max(child_work) }),
        }
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand, capacity: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("cache invalidation leaf source or state changed") }
fn allocation(progress: RetainedCloneProgress) -> ValueError { ValueError::literal(ValueRefusalKind::AllocationFailed, "cache invalidation leaf allocation refused").with_retained_progress(progress) }
fn partial(turn: OriginalRetirementPoll) -> OriginalRetirementPoll {
    match turn { RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work }, RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())), work: turn.work }) }
}
