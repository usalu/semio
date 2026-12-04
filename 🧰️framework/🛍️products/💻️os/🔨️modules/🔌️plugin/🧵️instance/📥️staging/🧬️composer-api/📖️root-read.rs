//! 📖️ Mounted instance access to its Original-funded root read.
use super::*;
pub use semio_plugin_instance_children::children_root_read::OwnedRootRead;

/// 🧺️ Private mounted custody for a future paid member-read lifecycle.
pub struct MountedMemberReadSlot<T: semio_framework_value::retirement::RetireOwned + Sync> {
    owner: Option<Box<OwnedMemberReadBirth<T>>>,
}
impl<T: semio_framework_value::retirement::RetireOwned + Sync> MountedMemberReadSlot<T> {
    /// 🌱️ An empty slot has no allocated member control.
    pub fn empty() -> Self { Self { owner: None } }
    /// 🏁️ Reports that no member control remains in mounted custody.
    pub fn terminal_is_empty(&self) -> bool { self.owner.is_none() }
}
impl<T: semio_framework_value::retirement::RetireOwned + Sync> Drop for MountedMemberReadSlot<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "mounted member control requires original paid retirement") }
}

/// 🏗️ Retains the paid allocation and constructor custody for one member-read control.
pub struct OwnedMemberReadBirth<T: semio_framework_value::retirement::RetireOwned + Sync> {
    member: std::mem::ManuallyDrop<Option<Box<(OwnedMemberRead<T>, semio_framework_job::OriginalSourceBinding)>>>,
    admission: semio_framework_job::OriginalConstructionAdmission,
    ready: bool,
}
impl<T: semio_framework_value::retirement::RetireOwned + Sync> OwnedMemberReadBirth<T> {
    /// 🌱️ Creates only the caller-resident constructor control.
    pub fn empty() -> Self { Self { member: std::mem::ManuallyDrop::new(None), admission: Default::default(), ready: false } }
    /// 📏️ Quotes the exact retained control allocation.
    pub fn birth_demand() -> semio_framework_job::OriginalConstructionDemand {
        let bytes = std::mem::size_of::<(OwnedMemberRead<T>, semio_framework_job::OriginalSourceBinding)>();
        semio_framework_job::OriginalConstructionDemand { items: 1, copy_bytes: bytes + std::mem::size_of::<Box<(OwnedMemberRead<T>, semio_framework_job::OriginalSourceBinding)>>(), capacity_bytes: bytes, release_bytes: 0, depth: 1 }
    }
    /// 🏁️ Reports that the born control is ready for its constructor to settle.
    pub fn is_ready(&self) -> bool { self.ready }
    /// 🧾️ Reports whether the original construction receipt has retired.
    pub fn admission_is_empty(&self) -> bool { self.admission.terminal_is_empty() }
    /// 🔁️ Resets a completed construction before returning its receipt.
    pub fn reset_admission(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.admission.reset_step(cx) }
    /// ♻️ Returns the original constructor custody.
    pub fn close_admission(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> { self.admission.close_step(cx) }
    /// 🎟️ Admits and settles the actual member-control allocation under this Source.
    pub fn admit(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::OriginalConstructionStatus, semio_framework_job::OriginalTurnFailure> {
        if self.ready {
            let member = self.member.as_ref().ok_or_else(|| semio_framework_value::ValueError::invariant("ready member control is absent"))?;
            if !member.1.matches(cx) { return Err(semio_framework_value::ValueError::invariant("member control changed its original caller").into()) }
            return Ok(semio_framework_job::OriginalConstructionStatus::Ready)
        }
        let demand = Self::birth_demand();
        let binding = semio_framework_job::OriginalSourceBinding::borrow(cx);
        let status = semio_framework_job::admit_original_construction(cx, &mut self.member, &mut self.admission, demand, 1, |_, _| {
            let member = Box::new((OwnedMemberRead::empty(), binding));
            semio_framework_value::RetainedWorkOutcome { result: Ok((member, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })), work: 1 }
        })?;
        if status == semio_framework_job::OriginalConstructionStatus::Ready && !self.ready {
            let quote = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(quote) { return Ok(semio_framework_job::OriginalConstructionStatus::Pending) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); self.ready = true;
        }
        Ok(status)
    }
    /// 👁️ Lends the settled control only to the same Original caller.
    pub fn member_mut(&mut self, cx: &StepContext<'_>) -> Result<&mut OwnedMemberRead<T>, semio_framework_job::OriginalTurnFailure> {
        if !self.ready || !self.admission.terminal_is_empty() { return Err(semio_framework_value::ValueError::invariant("member control construction is unsettled").into()) }
        let member = self.member.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("member control is absent"))?;
        if !member.1.matches(cx) { return Err(semio_framework_value::ValueError::invariant("member control changed its original caller").into()) }
        Ok(&mut member.0)
    }
    /// 🏁️ Reports complete member and constructor retirement.
    pub fn terminal_is_empty(&self) -> bool { self.member.is_none() && self.admission.terminal_is_empty() && !self.ready }
    /// ♻️ Closes the member lifecycle before releasing its paid allocation.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
        if !self.admission.terminal_is_empty() { self.admission.close_step(cx)?; return Ok(false) }
        let Some(member) = self.member.as_mut() else { return Ok(true) };
        if !member.1.matches(cx) { return Err(ValueError::invariant("member control changed its original caller").into()) }
        if !member.0.terminal_is_empty() { member.0.close(cx)?; return Ok(false) }
        let bytes = std::mem::size_of::<(OwnedMemberRead<T>, semio_framework_job::OriginalSourceBinding)>();
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Box<(OwnedMemberRead<T>, semio_framework_job::OriginalSourceBinding)>>>() + std::mem::size_of::<bool>(), release_bytes: bytes, depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            drop(self.member.take()); self.ready = false;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.terminal_is_empty())
    }
}
impl<T: semio_framework_value::retirement::RetireOwned + Sync> Drop for OwnedMemberReadBirth<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "member control requires paid retirement") }
}

/// 🧺️ One caller-resident member read, its paid pages and its selected row.
pub struct OwnedMemberRead<T: semio_framework_value::retirement::RetireOwned + Sync> {
    root: OwnedRootRead<T>,
    query: OwnedPagedChildQuery,
    row: semio_plugin_decl_surface::InlineChildRowSlot,
    binding: Option<semio_framework_job::OriginalSourceBinding>,
    parent: [u8; 256],
    parent_len: usize,
    index: usize,
    closing: bool,
}
impl<T: semio_framework_value::retirement::RetireOwned + Sync> OwnedMemberRead<T> {
    /// 🌱️ Creates the caller-resident control with no acquired Store read or page backing.
    pub fn empty() -> Self { Self { root: OwnedRootRead::empty(), query: OwnedPagedChildQuery::empty(), row: semio_plugin_decl_surface::InlineChildRowSlot::empty(), binding: None, parent: [0; 256], parent_len: 0, index: 0, closing: false } }
    fn matches(&self, parent: &str, index: usize) -> bool { self.parent_len == parent.len() && &self.parent[..self.parent_len] == parent.as_bytes() && self.index == index }
    /// 🏁️ Confirms the row, page owner, Store source and caller binding have retired.
    pub fn terminal_is_empty(&self) -> bool { self.row.terminal_is_empty() && self.query.terminal_is_empty() && self.root.terminal_is_empty() && self.binding.is_none() && !self.closing }
    /// ♻️ Returns the row, pages and source in that order under the same Original caller.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
        if self.terminal_is_empty() { return Ok(true) }
        if !self.binding.is_some_and(|binding| binding.matches(cx)) { return Err(ValueError::invariant("member read changed its original caller").into()) }
        if cx.retirement_should_yield() { return Ok(false) }
        if !self.closing {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(false) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); self.closing = true; return Ok(false)
        }
        if !self.row.terminal_is_empty() {
            let demand = self.row.clear_demand().ok_or_else(|| ValueError::invariant("member row has no cleanup demand"))?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = self.row.clear(effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.result.map(RetainedCloneStep::Complete), work: result.work })
            })?;
            return Ok(false)
        }
        if !self.query.terminal_is_empty() { self.query.close(cx)?; return Ok(false) }
        if !self.root.terminal_is_empty() { self.root.close(cx)?; return Ok(false) }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>() + self.parent.len() + 2 * std::mem::size_of::<usize>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.binding = None; self.parent.fill(0); self.parent_len = 0; self.index = 0; self.closing = false;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.terminal_is_empty())
    }
}
impl<T: semio_framework_value::retirement::RetireOwned + Sync> Drop for OwnedMemberRead<T> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "member read requires paid close") }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    /// 🏗️ Creates caller-resident Original construction for a member-read control.
    pub fn member_read_birth(&self) -> OwnedMemberReadBirth<A::Snapshot> { OwnedMemberReadBirth::empty() }
    /// 🌱️ Creates a caller-resident member-read control for this mounted app.
    pub fn member_read_owner(&self) -> OwnedMemberRead<A::Snapshot> { OwnedMemberRead::empty() }
    /// 🧵️ Advances one paid read, page admission or row query on the exact mounted Store.
    pub fn advance_member_read(&self, parent_id: &str, index: usize, owner: &mut OwnedMemberRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        cx.original_source_parent()?;
        if parent_id.is_empty() || parent_id.len() > owner.parent.len() || index > 64 { return Err(ValueError::invariant("member read request exceeds its bound").into()) }
        if owner.closing || owner.binding.is_some_and(|binding| !binding.matches(cx) || !owner.matches(parent_id, index)) { return Err(ValueError::invariant("member read changed its original request or caller or is closing").into()) }
        if cx.is_cancelled() || cx.should_yield() { return Ok(None) }
        if owner.binding.is_none() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>() + parent_id.len() + 2 * std::mem::size_of::<usize>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(None) }
            let binding = semio_framework_job::OriginalSourceBinding::borrow(cx);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); owner.parent[..parent_id.len()].copy_from_slice(parent_id.as_bytes()); owner.parent_len = parent_id.len(); owner.index = index; owner.binding = Some(binding); return Ok(None)
        }
        if !self.admit_owned_root_read(parent_id, &mut owner.root, cx)? { return Ok(None) }
        if !self.admit_paged_child_query_page(&mut owner.query, cx)? { return Ok(None) }
        self.child_row_with_owned_root_read_paid(&owner.root, parent_id, index, &mut owner.query, &mut owner.row, cx)
    }
    /// 👁️ Rechecks the mounted Store before lending this caller's selected row.
    pub fn member_read_row<'a>(&self, parent_id: &str, index: usize, owner: &'a mut OwnedMemberRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<Option<&'a semio_plugin_decl_surface::InlineChildRow>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if owner.closing || !owner.binding.is_some_and(|binding| binding.matches(cx)) || !owner.matches(parent_id, index) { return Err(ValueError::invariant("member read changed its original request or caller").into()) }
        if !self.admit_owned_root_read(parent_id, &mut owner.root, cx)? { return Ok(None) }
        Ok(owner.row.row())
    }
    /// 🌱️ Creates an empty caller-resident root-read control owner.
    pub fn root_read_owner(&self) -> OwnedRootRead<A::Snapshot> { OwnedRootRead::empty() }
    /// 🧵️ Queries only this caller's sealed root read through its independently paid paged frame.
    pub fn child_row_with_owned_root_read_paid(&self, root: &OwnedRootRead<A::Snapshot>, parent_id: &str, index: usize, query: &mut OwnedPagedChildQuery, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, semio_framework_job::OriginalTurnFailure> {
        let read = root.read_for_original(cx)?;
        self.child_row_with_paged_query_paid(read, parent_id, index, query, output, cx)
    }
    /// 🎟️ Issues and seals the current named Store read.
    pub fn admit_owned_root_read(&self, parent_id: &str, owner: &mut OwnedRootRead<A::Snapshot>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        semio_plugin_instance_children::children_root_read::admit_owned_root_read::<A>(&self.stores.store, parent_id, owner, cx)
    }
}
