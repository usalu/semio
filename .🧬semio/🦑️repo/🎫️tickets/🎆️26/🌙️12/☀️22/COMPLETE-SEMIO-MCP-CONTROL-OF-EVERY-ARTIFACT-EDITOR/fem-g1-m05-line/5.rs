//! 📄️ Paged world-snapshot publication: process backing recovery, fixed order, page credit, page lease and the page visual job.

use super::*;

//#region 📦️PageVisualJob

/// 📄️ Owns one snapshot page until a funded transfer or cancellation.
pub struct Fem3dFundedSnapshotPage {
    kind: World3dSnapshotPageKind,
    page: Option<World3dSnapshotPage>,
    terminal: bool,
    identity: Option<(u64, u64)>,
    sealed: bool,
}

impl Fem3dFundedSnapshotPage {
    pub const ALLOCATION_BYTES: usize = WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY + size_of::<Option<World3dSnapshotItem>>() * WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY;

    pub fn new(kind: World3dSnapshotPageKind) -> Self { Self { kind, page: None, terminal: false, identity: None, sealed: false } }

    pub fn is_allocated(&self) -> bool { self.page.is_some() }

    pub fn push_string(&mut self, value: &str, cx: &mut StepContext<'_>) -> Result<Option<semio_ui_scene::World3dSnapshotSpan>, semio_framework_job::OriginalTurnFailure> {
        if self.identity != Some((cx.operation().0, cx.generation().0)) { return Err(ValueError::invariant("snapshot page source identity changed").into()); }
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < value.len() { return Ok(None); }
        let span = self.page.as_mut().ok_or_else(|| ValueError::invariant("snapshot page is absent"))?.push_string(value).map_err(|_| ValueError::invariant("snapshot page string failed"))?;
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: value.len(), ..Default::default() })?;
        Ok(Some(span))
    }

    pub fn push_item(&mut self, item: World3dSnapshotItem, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.identity != Some((cx.operation().0, cx.generation().0)) { return Err(ValueError::invariant("snapshot page source identity changed").into()); }
        let bytes = size_of::<World3dSnapshotItem>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        self.page.as_mut().ok_or_else(|| ValueError::invariant("snapshot page is absent"))?.push_item(item).map_err(|_| ValueError::invariant("snapshot page item failed"))?;
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        Ok(true)
    }

    pub fn seal(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.identity != Some((cx.operation().0, cx.generation().0)) { return Err(ValueError::invariant("snapshot page source identity changed").into()); }
        if self.sealed { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 { return Ok(false); }
        self.page.as_mut().ok_or_else(|| ValueError::invariant("snapshot page is absent"))?.seal().map_err(|_| ValueError::invariant("snapshot page seal failed"))?;
        self.sealed = true;
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        Ok(true)
    }

    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.terminal { return Err(ValueError::invariant("snapshot page owner is terminal").into()); }
        if self.identity.is_some_and(|identity| identity != (cx.operation().0, cx.generation().0)) { return Err(ValueError::invariant("snapshot page source identity changed").into()); }
        if self.page.is_some() { return Ok(true); }
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_capacity_bytes < Self::ALLOCATION_BYTES { return Ok(false); }
        self.page = Some(World3dSnapshotPage::new(self.kind));
        self.identity = Some((cx.operation().0, cx.generation().0));
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: Self::ALLOCATION_BYTES, ..Default::default() })?;
        Ok(true)
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.identity.is_some_and(|identity| identity != (cx.operation().0, cx.generation().0)) { return Err(ValueError::invariant("snapshot page source identity changed").into()); }
        if self.page.is_none() && self.terminal { return Ok(true); }
        cx.with_original_retirement(|cx| {
            let grant = cx.retained_grant();
            let bytes = if self.page.is_some() { Self::ALLOCATION_BYTES } else { 0 };
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < bytes { return Ok(false); }
            self.page = None;
            self.terminal = true;
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() })?;
            Ok(true)
        })
    }
}

impl Drop for Fem3dFundedSnapshotPage {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.page.is_none(), "funded snapshot page dropped before transfer or retirement"); }
}

/// 🗂️ Owns the paid snapshot slot and every page admitted to it.
pub struct Fem3dFundedSnapshotSlot {
    descriptor: World3dSnapshotDescriptor,
    token: Option<World3dSnapshotWriteToken>,
    lease: Option<World3dSnapshotLease>,
    identity: Option<(u64, u64)>,
    admitted: usize,
    closing: bool,
    terminal: bool,
}

impl Fem3dFundedSnapshotSlot {
    pub const DIRECTORY_BYTES: usize = size_of::<Option<Box<World3dSnapshotPage>>>() * semio_ui_scene::WORLD3D_SNAPSHOT_PAGE_CAPACITY;
    pub const PAGE_WRAPPER_BYTES: usize = size_of::<World3dSnapshotPage>();
    pub const ADMITTED_PAGE_BYTES: usize = Fem3dFundedSnapshotPage::ALLOCATION_BYTES + Self::PAGE_WRAPPER_BYTES;

    pub fn new(descriptor: World3dSnapshotDescriptor) -> Self {
        Self { descriptor, token: None, lease: None, identity: None, admitted: 0, closing: false, terminal: false }
    }
    pub fn snapshot(&self) -> Option<World3dSnapshotLease> { if self.closing { None } else { self.lease } }
    fn check(&self, cx: &StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        if self.identity.is_some_and(|identity| identity != (cx.operation().0, cx.generation().0)) { return Err(ValueError::invariant("snapshot slot source identity changed").into()); }
        Ok(())
    }
    pub fn begin(&mut self, store: &World3dSnapshotStore, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.check(cx)?;
        if self.terminal || self.closing { return Err(ValueError::invariant("snapshot slot is closing").into()); }
        if self.token.is_some() || self.lease.is_some() { return Ok(true); }
        if self.descriptor.generation != cx.generation().0 { return Err(ValueError::invariant("snapshot slot generation changed").into()); }
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_capacity_bytes < Self::DIRECTORY_BYTES { return Ok(false); }
        self.token = Some(world3d_snapshot_begin(store, self.descriptor).map_err(|_| ValueError::invariant("snapshot slot admission failed"))?);
        self.identity = Some((cx.operation().0, cx.generation().0));
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: Self::DIRECTORY_BYTES, ..Default::default() })?;
        Ok(true)
    }
    pub fn seal(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.check(cx)?;
        if self.closing || self.terminal { return Err(ValueError::invariant("snapshot slot is closing").into()); }
        if self.lease.is_some() { return Ok(true); }
        let token = self.token.ok_or_else(|| ValueError::invariant("snapshot slot is absent"))?;
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<World3dSnapshotLease>() { return Ok(false); }
        let lease = world3d_snapshot_seal(token).map_err(|_| ValueError::invariant("snapshot slot seal failed"))?;
        self.token = None;
        self.lease = Some(lease);
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<World3dSnapshotLease>(), ..Default::default() })?;
        Ok(true)
    }
    pub fn admit_page(&mut self, source: &mut Fem3dFundedSnapshotPage, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.check(cx)?;
        if self.closing || self.terminal || self.token.is_none() || source.identity != self.identity || source.page.is_none() { return Err(ValueError::invariant("snapshot page ownership mismatch").into()); }
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<World3dSnapshotPage>() || grant.maximum_capacity_bytes < Self::PAGE_WRAPPER_BYTES { return Ok(false); }
        let page = source.page.take().expect("checked page");
        if let Err(rejected) = world3d_snapshot_admit_page(self.token.expect("checked slot"), page) {
            source.page = Some(rejected.page);
            return Err(ValueError::invariant("snapshot page admission failed").into());
        }
        source.terminal = true;
        self.admitted += 1;
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<World3dSnapshotPage>(), retained_capacity_bytes: Self::PAGE_WRAPPER_BYTES, ..Default::default() })?;
        Ok(true)
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.check(cx)?;
        if self.token.is_none() && self.lease.is_none() && self.terminal { return Ok(true); }
        cx.with_original_retirement(|cx| {
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() { return Ok(false); }
            if self.token.is_none() && self.lease.is_none() {
                if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(false); }
                self.terminal = true;
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                return Ok(true);
            }
            let (done, progress) = self.close_with_grant(grant)?;
            if progress != RetainedCloneProgress::default() { cx.consume_fuel(1); cx.consume_retained(progress)?; }
            Ok(done)
        })
    }
    fn close_with_grant(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if self.token.is_none() && self.lease.is_none() { self.terminal = true; return Ok((true, Default::default())); }
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok((false, Default::default())); }
        if !self.closing {
            if let Some(token) = self.token { world3d_snapshot_abort_write(token).map_err(|_| ValueError::invariant("snapshot slot close failed"))?; }
            else { world3d_snapshot_begin_close(self.lease.expect("live lease")).map_err(|_| ValueError::invariant("snapshot lease close failed"))?; }
            self.closing = true;
            return Ok((false, RetainedCloneProgress { copied_items: 1, ..Default::default() }));
        }
        let bytes = if self.admitted == 0 { Self::DIRECTORY_BYTES } else { Self::ADMITTED_PAGE_BYTES };
        if grant.maximum_release_bytes < bytes { return Ok((false, Default::default())); }
        let done = if let Some(token) = self.token { world3d_snapshot_abort_write_step(token) } else { world3d_snapshot_close_step(self.lease.expect("live lease")) }.map_err(|_| ValueError::invariant("snapshot slot retirement failed"))?;
        if done { self.token = None; self.lease = None; self.terminal = true; } else { self.admitted = self.admitted.checked_sub(1).ok_or_else(|| ValueError::invariant("snapshot slot page count changed"))?; }
        Ok((done, RetainedCloneProgress { copied_items: 1, released_bytes: bytes, ..Default::default() }))
    }
}

impl Drop for Fem3dFundedSnapshotSlot {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.token.is_none() && self.lease.is_none()), "funded snapshot slot dropped before retirement or transfer"); }
}

/// 🎞️ Advances one original-turn page operation at a time while retaining partial custody.
pub struct Fem3dFundedSnapshotWork {
    slot: Fem3dFundedSnapshotSlot,
    page: Option<Fem3dFundedSnapshotPage>,
    phase: u8,
    closing: bool,
}

/// 📦️ Retains snapshot and native resource custody in the existing controlled owner.
pub fn fem3d_snapshot_bundle<R: semio_framework_value::retirement::RetireOwned>(work: Fem3dFundedSnapshotWork, resources: R) -> Result<semio_framework_value::retirement::controlled::ControlledRetirement<(Fem3dFundedSnapshotWork, R)>, (ValueError, (Fem3dFundedSnapshotWork, R))> {
    semio_framework_value::retirement::controlled::ControlledRetirement::new((work, resources))
}

impl Fem3dFundedSnapshotWork {
    pub fn new(descriptor: World3dSnapshotDescriptor) -> Self { Self { slot: Fem3dFundedSnapshotSlot::new(descriptor), page: None, phase: 0, closing: false } }
    pub fn snapshot(&self) -> Option<World3dSnapshotLease> { self.slot.snapshot() }
    pub fn begin(&mut self, store: &World3dSnapshotStore, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("snapshot work is closing").into()); }
        self.slot.begin(store, cx)
    }
    pub fn begin_page(&mut self, kind: World3dSnapshotPageKind, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if self.closing || self.slot.token.is_none() || self.page.is_some() { return Err(ValueError::invariant("snapshot page work is out of order").into()); }
        let bytes = size_of::<Option<Fem3dFundedSnapshotPage>>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        self.page = Some(Fem3dFundedSnapshotPage::new(kind));
        self.phase = 1;
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        Ok(true)
    }
    pub fn allocate_page(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if self.closing || self.phase != 1 { return Err(ValueError::invariant("snapshot page allocation is out of order").into()); }
        let ready = self.page.as_mut().expect("active page").advance(cx)?;
        if ready { self.phase = 2; }
        Ok(ready)
    }
    pub fn push_string(&mut self, value: &str, cx: &mut StepContext<'_>) -> Result<Option<semio_ui_scene::World3dSnapshotSpan>, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if self.closing || self.phase != 2 { return Err(ValueError::invariant("snapshot page write is out of order").into()); }
        self.page.as_mut().expect("active page").push_string(value, cx)
    }
    pub fn push_item(&mut self, item: World3dSnapshotItem, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if self.closing || self.phase != 2 { return Err(ValueError::invariant("snapshot page write is out of order").into()); }
        self.page.as_mut().expect("active page").push_item(item, cx)
    }
    pub fn finish_page(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if self.closing { return Err(ValueError::invariant("snapshot work is closing").into()); }
        match self.phase {
            2 => { if self.page.as_mut().expect("active page").seal(cx)? { self.phase = 3; } Ok(false) }
            3 => {
                let page = self.page.as_mut().expect("active page");
                if page.terminal || self.slot.admit_page(page, cx)? { self.phase = 4; }
                Ok(false)
            }
            4 => {
                let bytes = size_of::<Option<Fem3dFundedSnapshotPage>>();
                let grant = cx.retained_grant();
                if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
                self.page = None;
                self.phase = 0;
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                Ok(true)
            }
            _ => Err(ValueError::invariant("snapshot page finish is out of order").into()),
        }
    }
    pub fn seal(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if self.closing || self.page.is_some() { return Err(ValueError::invariant("snapshot work still owns a page").into()); }
        self.slot.seal(cx)
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        self.slot.check(cx)?;
        if !self.closing {
            return cx.with_original_retirement(|cx| {
                let grant = cx.retained_grant();
                if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(false); }
                self.closing = true;
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                Ok(false)
            });
        }
        if let Some(page) = self.page.as_mut() {
            if !page.terminal {
                page.close_step(cx)?;
                return Ok(false);
            }
            return cx.with_original_retirement(|cx| {
                let bytes = size_of::<Option<Fem3dFundedSnapshotPage>>();
                let grant = cx.retained_grant();
                if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
                self.page = None;
                self.phase = 0;
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                Ok(false)
            });
        }
        self.slot.close_step(cx)
    }
}

impl semio_framework_value::retirement::RetireOwned for Fem3dFundedSnapshotWork {
    type RetirementCursor = Self;
    fn retirement_seed(mut self) -> Self { self.closing = true; self }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

impl semio_framework_value::retirement::RetirementCursor for Fem3dFundedSnapshotWork {
    fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(page) = self.page.as_ref() {
            return Ok(if page.page.is_some() { RetirementDemand { release_bytes: Fem3dFundedSnapshotPage::ALLOCATION_BYTES, depth: 1, ..Default::default() } } else { RetirementDemand { copy_bytes: size_of::<Option<Fem3dFundedSnapshotPage>>(), depth: 1, ..Default::default() } });
        }
        semio_framework_value::retirement::RetirementCursor::next_demand(&self.slot, body)
    }
    fn close_into<'r>(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        use semio_framework_value::retirement::RetirementStep;
        if self.page.is_none() && self.slot.token.is_none() && self.slot.lease.is_none() { return Ok(reply.complete(Ok(RetirementStep::Complete(0)))); }
        let grant = effect.grant();
        let demand = self.next_demand(0)?;
        if effect.maximum_work_units() == 0 || grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted))); }
        let step = match effect.performed(1) {
            Ok(true) => {
                let result = if let Some(page) = self.page.as_mut() {
                    if page.page.is_some() {
                        page.page = None;
                        page.terminal = true;
                        Ok((false, RetainedCloneProgress { copied_items: 1, released_bytes: Fem3dFundedSnapshotPage::ALLOCATION_BYTES, ..Default::default() }))
                    } else {
                        self.page = None;
                        self.phase = 0;
                        Ok((false, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<Fem3dFundedSnapshotPage>>(), ..Default::default() }))
                    }
                } else { self.slot.close_with_grant(grant) };
                match result {
                    Ok((_, progress)) if progress != RetainedCloneProgress::default() => RetirementStep::Progress(progress, 1),
                    Ok((true, _)) => RetirementStep::Complete(1),
                    Ok(_) => RetirementStep::Pending(1),
                    Err(error) => RetirementStep::Failure(error.into(), 1),
                }
            }
            Ok(false) => RetirementStep::Failure(ValueError::invariant("snapshot work retirement exceeded its work grant").into(), 1),
            Err(error) => RetirementStep::Failure(error.into(), 1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(&mut self, _body: usize, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, _: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, ValueError> { Err(ValueError::invariant("snapshot work close has no unrecorded callback")) }
    fn terminal_is_empty(&self) -> bool { self.page.is_none() && self.slot.token.is_none() && self.slot.lease.is_none() }
    fn terminal_release_bytes(&self) -> Option<usize> { (self.page.is_none() && self.slot.token.is_none() && self.slot.lease.is_none()).then_some(size_of::<Self>()) }
}

impl semio_framework_value::retirement::RetireOwned for Fem3dFundedSnapshotSlot {
    type RetirementCursor = Self;
    fn retirement_seed(mut self) -> Self { self.terminal = true; self }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

impl semio_framework_value::retirement::RetirementCursor for Fem3dFundedSnapshotSlot {
    fn next_demand(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(if self.token.is_none() && self.lease.is_none() { Default::default() } else if !self.closing { RetirementDemand { depth: 1, ..Default::default() } } else { RetirementDemand { release_bytes: if self.admitted == 0 { Self::DIRECTORY_BYTES } else { Self::ADMITTED_PAGE_BYTES }, depth: 1, ..Default::default() } })
    }
    fn close_into<'r>(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        use semio_framework_value::retirement::RetirementStep;
        if self.token.is_none() && self.lease.is_none() { return Ok(reply.complete(Ok(RetirementStep::Complete(0)))); }
        let grant = effect.grant();
        let demand = self.next_demand(0)?;
        if effect.maximum_work_units() == 0 || grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_release_bytes < demand.release_bytes { return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted))); }
        let step = match effect.performed(1) {
            Ok(true) => match self.close_with_grant(grant) {
                Ok((_, progress)) if progress != RetainedCloneProgress::default() => RetirementStep::Progress(progress, 1),
                Ok((true, _)) => RetirementStep::Complete(1),
                Ok(_) => RetirementStep::Pending(1),
                Err(error) => RetirementStep::Failure(error.into(), 1),
            },
            Ok(false) => RetirementStep::Failure(ValueError::invariant("snapshot slot retirement exceeded its work grant").into(), 1),
            Err(error) => RetirementStep::Failure(error.into(), 1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(&mut self, _body: usize, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, _: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, ValueError> { Err(ValueError::invariant("snapshot slot close has no unrecorded callback")) }
    fn terminal_is_empty(&self) -> bool { self.token.is_none() && self.lease.is_none() }
    fn terminal_release_bytes(&self) -> Option<usize> { (self.token.is_none() && self.lease.is_none()).then_some(size_of::<Self>()) }
}

impl semio_framework_value::retirement::RetireOwned for Fem3dFundedSnapshotPage {
    type RetirementCursor = Self;
    fn retirement_seed(mut self) -> Self { self.terminal = true; self }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

impl semio_framework_value::retirement::RetirementCursor for Fem3dFundedSnapshotPage {
    fn next_demand(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(if self.page.is_some() { RetirementDemand { release_bytes: Self::ALLOCATION_BYTES, depth: 1, ..Default::default() } } else { Default::default() })
    }
    fn close_into<'r>(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, reply: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, ValueError> {
        use semio_framework_value::retirement::RetirementStep;
        if self.page.is_none() { return Ok(reply.complete(Ok(RetirementStep::Complete(0)))); }
        let grant = effect.grant();
        if effect.maximum_work_units() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_release_bytes < Self::ALLOCATION_BYTES { return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted))); }
        let step = match effect.performed(1) {
            Ok(true) => { self.page = None; RetirementStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: Self::ALLOCATION_BYTES, ..Default::default() }, 1) }
            Ok(false) => RetirementStep::Failure(ValueError::invariant("snapshot page retirement exceeded its work grant").into(), 1),
            Err(error) => RetirementStep::Failure(error.into(), 1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(&mut self, _body: usize, _: &mut semio_framework_value::RetainedAllocationEffect<'_>, _: semio_framework_value::retained_clone::OriginalEffectReply<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>) -> Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r, semio_framework_value::retirement::RetirementStep, semio_framework_value::OriginalRetirementFailure>, ValueError> { Err(ValueError::invariant("snapshot page close has no unrecorded callback")) }
    fn terminal_is_empty(&self) -> bool { self.page.is_none() }
    fn terminal_release_bytes(&self) -> Option<usize> { self.page.is_none().then_some(size_of::<Self>()) }
}

pub struct FixedOrder<const N: usize> {
    pub slots: Box<[Option<usize>; N]>,
    pub len: usize,
}

pub(super) enum Fem3dRecoveredBacking {
    SolverScalar(Box<[std::mem::MaybeUninit<Fem3dSolverScalar>; FEM3D_SOLVER_FIELDS_PER_PAGE]>),
    SolverInitialized(Box<[bool; FEM3D_SOLVER_FIELDS_PER_PAGE]>),
    RegionOrder(Box<[Option<usize>; MAXIMUM_REGIONS]>),
    ElementOrder(Box<[Option<usize>; MAXIMUM_ELEMENTS]>),
}

const FEM3D_RECOVERED_BACKING_CAPACITY: usize = SHELL_CAPACITY * FEM3D_PROCESS_BACKING_ITEMS;

struct Fem3dBackingRecovery {
    owners: [Option<Fem3dRecoveredBacking>; FEM3D_RECOVERED_BACKING_CAPACITY],
    pending: usize,
}

impl Fem3dBackingRecovery {
    pub(super) const fn new() -> Self {
        Self { owners: [const { None }; FEM3D_RECOVERED_BACKING_CAPACITY], pending: 0 }
    }
}

thread_local! {
    static FEM3D_BACKING_RECOVERY: RefCell<Fem3dBackingRecovery> = const { RefCell::new(Fem3dBackingRecovery::new()) };
}

pub(super) fn recover_fem3d_backing(owner: Fem3dRecoveredBacking) -> bool {
    FEM3D_BACKING_RECOVERY.with(|recovery| {
        let Ok(mut recovery) = recovery.try_borrow_mut() else { return false };
        let Some(slot) = recovery.owners.iter_mut().find(|slot| slot.is_none()) else { return false };
        *slot = Some(owner);
        recovery.pending += 1;
        true
    })
}

/// 🧺 Reports detached backing pages awaiting a funded release.
pub fn recovered_fem3d_backing_pending() -> bool {
    FEM3D_BACKING_RECOVERY.with(|recovery| recovery.borrow().pending != 0)
}

pub fn close_recovered_fem3d_backing(maximum_bytes: usize) -> Option<(usize, usize)> {
    FEM3D_BACKING_RECOVERY.with(|recovery| {
        let mut recovery = recovery.borrow_mut();
        if recovery.pending == 0 { return None; }
        let owner = recovery.owners.iter_mut().find(|slot| slot.is_some())?;
        let bytes = match owner.as_ref()? {
            Fem3dRecoveredBacking::SolverScalar(_) => FEM3D_SOLVER_SCALAR_PAGE_BYTES,
            Fem3dRecoveredBacking::SolverInitialized(_) => FEM3D_SOLVER_INITIALIZED_PAGE_BYTES,
            Fem3dRecoveredBacking::RegionOrder(_) => FEM3D_REGION_ORDER_BYTES,
            Fem3dRecoveredBacking::ElementOrder(_) => FEM3D_ELEMENT_ORDER_BYTES,
        };
        if maximum_bytes < bytes {
            return Some((0, 0));
        }
        let owner = owner.take()?;
        recovery.pending -= 1;
        match owner {
            Fem3dRecoveredBacking::SolverScalar(owner) => drop(owner),
            Fem3dRecoveredBacking::SolverInitialized(owner) => drop(owner),
            Fem3dRecoveredBacking::RegionOrder(owner) => drop(owner),
            Fem3dRecoveredBacking::ElementOrder(owner) => drop(owner),
        }
        Some((1, bytes))
    })
}

impl<const N: usize> FixedOrder<N> {
    pub fn new(backing: &mut Fem3dBackingCredit) -> Result<Self, ()> {
        let bytes = size_of::<Option<usize>>() * N;
        if !backing.claim(bytes) {
            return Err(());
        }
        Ok(Self { slots: Box::new([None; N]), len: 0 })
    }

    pub fn push(&mut self, value: usize) -> Result<(), ()> {
        let Some(slot) = self.slots.get_mut(self.len) else { return Err(()) };
        *slot = Some(value);
        self.len += 1;
        Ok(())
    }

    pub fn get(&self, index: usize) -> Option<usize> {
        self.slots.get(index).copied().flatten()
    }

    fn swap(&mut self, left: usize, right: usize) {
        self.slots.swap(left, right);
    }
}

#[derive(Clone, Copy)]
pub struct Fem3dPageCredit {
    pub item_count: u32,
    pub byte_count: u32,
    pub draw_count: u32,
    pub draw_bytes: u32,
}

impl Fem3dPageCredit {
    fn descriptor(self, freshness: Fem3dVisualFreshness) -> World3dSnapshotDescriptor {
        World3dSnapshotDescriptor {
            revision: freshness.model_revision,
            generation: freshness.renderer_scene_generation,
            page_count: FEM3D_VISUAL_PAGES as u16,
            item_count: self.item_count,
            byte_count: self.byte_count,
            draw_count: 1,
            draw_instance_count: self.draw_count,
            draw_byte_count: self.draw_bytes,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Fem3dPageVisualLease {
    pub(super) freshness: Fem3dVisualFreshness,
    pub store: World3dSnapshotStore,
    pub snapshot: World3dSnapshotLease,
    close_started: bool,
}

impl Fem3dPageVisualLease {
    pub fn snapshot(&self) -> World3dSnapshotLease {
        self.snapshot
    }

    pub fn matches(&self, freshness: Fem3dVisualFreshness) -> bool {
        self.freshness == freshness
    }

    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if maximum_bytes < WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY {
            return (false, 0, 0);
        }
        if !self.close_started {
            if world3d_snapshot_begin_close(self.snapshot).is_err() {
                return (false, 0, 0);
            }
            self.close_started = true;
            return (false, 1, 0);
        }
        match world3d_snapshot_close_step(self.snapshot) {
            Ok(true) => (true, 1, 0),
            Ok(false) => (false, 1, WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY),
            Err(_) if world3d_snapshot_terminal_is_empty(self.snapshot) => (true, 1, 0),
            Err(_) => (false, 0, 0),
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.close_started && world3d_snapshot_terminal_is_empty(self.snapshot)
    }
}

impl Drop for Fem3dPageVisualLease {
    fn drop(&mut self) {
        if !self.terminal_is_empty() {
            let _ = world3d_snapshot_recover_lease(self.snapshot);
            self.close_started = true;
        }
    }
}

pub struct Fem3dPageVisualJob {
    pub(super) freshness: Fem3dVisualFreshness,
    pub credit: Fem3dPageCredit,
    pub stage: Fem3dVisualJobStage,
    store: World3dSnapshotStore,
    token: Option<World3dSnapshotWriteToken>,
    pages: [Option<World3dSnapshotPage>; FEM3D_VISUAL_PAGES],
    pub region_order: Option<FixedOrder<MAXIMUM_REGIONS>>,
    pub element_order: Option<FixedOrder<MAXIMUM_ELEMENTS>>,
    reserve_lane: usize,
    scalar_cursor: u8,
    order_input: usize,
    order_slot: usize,
    cursor: usize,
    pub(super) lookup_cursor: usize,
    pub(super) point_cursor: usize,
    item_phase: u8,
    face_anchor: Option<semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::Fem3dFaceAnchorCursor>,
    load_case_cursor: usize,
    pub(super) load_cursor: usize,
    solid_sum: [f64; 2],
    endpoint_a: [f64; 3],
    endpoint_b: [f64; 3],
    seal_cursor: usize,
    admit_cursor: usize,
    validated: bool,
    pub complete: Option<Fem3dPageVisualLease>,
    abort_started: bool,
}

/// 📦️ Scalar payload and active lengths for one visual page item.
#[derive(Clone, Copy)]
struct Fem3dVisualItemPayload {
    pub numbers: [f64; 16],
    number_len: u8,
    indexes: [u32; 8],
    index_len: u8,
    flags: u16,
}

impl Fem3dPageVisualJob {
    pub fn backing_usage(&self) -> (usize, usize) {
        let region = usize::from(self.region_order.is_some());
        let element = usize::from(self.element_order.is_some());
        (region + element, region * FEM3D_REGION_ORDER_BYTES + element * FEM3D_ELEMENT_ORDER_BYTES)
    }

    fn page_kind(index: usize) -> World3dSnapshotPageKind {
        match index {
            0 => World3dSnapshotPageKind::Mesh,
            1..=9 => World3dSnapshotPageKind::Instance,
            _ => World3dSnapshotPageKind::Status,
        }
    }

    pub fn new(store: World3dSnapshotStore, freshness: Fem3dVisualFreshness, credit: Fem3dPageCredit) -> Self {
        Self {
            freshness,
            credit,
            store,
            stage: Fem3dVisualJobStage::ReserveSnapshot,
            token: None,
            pages: std::array::from_fn(|_| None),
            region_order: None,
            element_order: None,
            reserve_lane: 0,
            scalar_cursor: 0,
            order_input: 0,
            order_slot: 0,
            cursor: 0,
            lookup_cursor: 0,
            point_cursor: 0,
            item_phase: 0,
            face_anchor: None,
            load_case_cursor: 0,
            load_cursor: 0,
            solid_sum: [0.0; 2],
            endpoint_a: [0.0; 3],
            endpoint_b: [0.0; 3],
            seal_cursor: 0,
            admit_cursor: 0,
            validated: false,
            complete: None,
            abort_started: false,
        }
    }

    pub fn stage(&self) -> Fem3dVisualJobStage {
        self.stage
    }

    fn advance(&mut self, stage: Fem3dVisualJobStage) {
        self.stage = stage;
        self.cursor = 0;
        self.lookup_cursor = 0;
        self.point_cursor = 0;
        self.item_phase = 0;
        self.face_anchor = None;
    }

    fn order_region_one(&mut self, doc: &Fem3dSnapshot) -> Result<bool, Vec<u8>> {
        let Some(order) = self.region_order.as_mut() else { return Err(b"fem3d.visual-region-order-owner".to_vec()) };
        if self.order_slot != 0 {
            let left = order.get(self.order_slot - 1).ok_or_else(|| b"fem3d.visual-region-order-left".to_vec())?;
            let right = order.get(self.order_slot).ok_or_else(|| b"fem3d.visual-region-order-right".to_vec())?;
            if doc.solids[left].id > doc.solids[right].id {
                order.swap(self.order_slot - 1, self.order_slot);
                self.order_slot -= 1;
                if self.order_slot == 0 {
                    self.order_input += 1;
                }
            } else {
                self.order_slot = 0;
                self.order_input += 1;
            }
            return Ok(false);
        }
        if self.order_input == doc.solids.len() {
            return Ok(true);
        }
        order.push(self.order_input).map_err(|()| b"fem3d.visual-region-order-capacity".to_vec())?;
        self.order_slot = order.len - 1;
        if self.order_slot == 0 {
            self.order_input += 1;
        }
        Ok(false)
    }

    fn order_element_one(&mut self, doc: &Fem3dSnapshot) -> Result<bool, Vec<u8>> {
        let Some(order) = self.element_order.as_mut() else { return Err(b"fem3d.visual-element-order-owner".to_vec()) };
        if self.order_slot != 0 {
            let left = order.get(self.order_slot - 1).ok_or_else(|| b"fem3d.visual-element-order-left".to_vec())?;
            let right = order.get(self.order_slot).ok_or_else(|| b"fem3d.visual-element-order-right".to_vec())?;
            if element_id(&doc.elements[left]) > element_id(&doc.elements[right]) {
                order.swap(self.order_slot - 1, self.order_slot);
                self.order_slot -= 1;
                if self.order_slot == 0 {
                    self.order_input += 1;
                }
            } else {
                self.order_slot = 0;
                self.order_input += 1;
            }
            return Ok(false);
        }
        if self.order_input == doc.elements.len() {
            return Ok(true);
        }
        order.push(self.order_input).map_err(|()| b"fem3d.visual-element-order-capacity".to_vec())?;
        self.order_slot = order.len - 1;
        if self.order_slot == 0 {
            self.order_input += 1;
        }
        Ok(false)
    }

    fn element_endpoints(element: &FemElement) -> (&str, &str) {
        match element {
            FemElement::Bar { start, end, .. } | FemElement::Frame { start, end, .. } => (start, end),
        }
    }

    fn push_item(&mut self, page: usize, strings: [Option<&str>; 4], payload: Fem3dVisualItemPayload) -> Result<(), Vec<u8>> {
        let Fem3dVisualItemPayload { numbers, number_len, indexes, index_len, flags } = payload;
        let owner = self.pages.get_mut(page).and_then(Option::as_mut).ok_or_else(|| b"fem3d.visual-page-owner".to_vec())?;
        let byte_count = strings.iter().try_fold(0usize, |total, value| total.checked_add(value.map_or(0, |text| text.len()))).ok_or_else(|| b"fem3d.visual-page-byte-overflow".to_vec())?;
        if owner.item_count() == WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY || owner.byte_count().checked_add(byte_count).is_none_or(|count| count > WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY) {
            return Err(b"fem3d.visual-page-credit".to_vec());
        }
        let first = match strings[0] {
            Some(value) => Some(owner.push_string(value).map_err(|_| b"fem3d.visual-page-string".to_vec())?),
            None => None,
        };
        let second = match strings[1] {
            Some(value) => Some(owner.push_string(value).map_err(|_| b"fem3d.visual-page-string".to_vec())?),
            None => None,
        };
        let third = match strings[2] {
            Some(value) => Some(owner.push_string(value).map_err(|_| b"fem3d.visual-page-string".to_vec())?),
            None => None,
        };
        let fourth = match strings[3] {
            Some(value) => Some(owner.push_string(value).map_err(|_| b"fem3d.visual-page-string".to_vec())?),
            None => None,
        };
        owner.push_item(World3dSnapshotItem { strings: [first, second, third, fourth], numbers, indexes, number_len, index_len, flags }).map_err(|_| b"fem3d.visual-page-item".to_vec())
    }

    fn instance_numbers(position: [f64; 3], scale: [f64; 3]) -> [f64; 16] {
        let mut numbers = [0.0; 16];
        numbers[..3].copy_from_slice(&position);
        numbers[3..7].copy_from_slice(&[0.0, 0.0, 0.0, 1.0]);
        numbers[7..10].copy_from_slice(&scale);
        numbers[10..14].copy_from_slice(&[0.35, 0.75, 0.95, 1.0]);
        numbers
    }

    fn field_numbers(field: Fem3dSolverScalar, position: [f64; 3], vector: [f64; 3], scalar: f64) -> [f64; 16] {
        let mut numbers = [0.0; 16];
        numbers[..3].copy_from_slice(&vector);
        numbers[3] = scalar;
        numbers[4] = field.residual[0];
        numbers[5] = field.residual[1];
        numbers[6] = field.residual[2];
        numbers[7] = field.reaction[0];
        numbers[8] = field.reaction[1];
        numbers[9] = field.reaction[2];
        numbers[10] = field.eigen_estimate;
        numbers[11..14].copy_from_slice(&position);
        numbers
    }

    fn progress_numbers(solver: &Fem3dSolverView) -> [f64; 16] {
        let mut numbers = [0.0; 16];
        numbers[0] = solver.residual_norm;
        numbers[1] = solver.tolerance;
        numbers[2] = solver.completed as f64;
        numbers
    }

    fn field_page(stage: Fem3dVisualJobStage, index: usize) -> usize {
        let base = match stage {
            Fem3dVisualJobStage::BuildDisplacementEntry => 10,
            Fem3dVisualJobStage::BuildResidualEntry => 12,
            Fem3dVisualJobStage::BuildReactionEntry => 14,
            Fem3dVisualJobStage::BuildContourEntry => 16,
            _ => 18,
        };
        base + index / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY
    }

    pub fn step_one(&mut self, doc: &Fem3dSnapshot, solver: &Fem3dSolverView, backing: &mut Fem3dBackingCredit, freshness: Fem3dVisualFreshness) -> Result<bool, Vec<u8>> {
        match self.stage {
            Fem3dVisualJobStage::ReserveSnapshot => {
                if doc.solids.len() > MAXIMUM_REGIONS || doc.nodes.len() > MAXIMUM_NODES || doc.elements.len() > MAXIMUM_ELEMENTS || doc.supports.len() > MAXIMUM_SUPPORTS || doc.nodes.len() > MAXIMUM_FIELDS {
                    return Err(b"fem3d.visual-maximum-plus-one".to_vec());
                }
                if self.reserve_lane == 0 {
                    self.token = Some(world3d_snapshot_begin(&self.store, self.credit.descriptor(self.freshness)).map_err(|_| b"fem3d.visual-page-preflight".to_vec())?);
                } else if self.reserve_lane == 1 {
                    self.region_order = Some(FixedOrder::new(backing).map_err(|_| b"fem3d.visual-region-order-admission".to_vec())?);
                } else if self.reserve_lane == 2 {
                    self.element_order = Some(FixedOrder::new(backing).map_err(|_| b"fem3d.visual-element-order-admission".to_vec())?);
                } else if let Some(page) = self.reserve_lane.checked_sub(3).filter(|page| *page < FEM3D_VISUAL_PAGES) {
                    self.pages[page] = Some(World3dSnapshotPage::new(Self::page_kind(page)));
                } else {
                    self.stage = Fem3dVisualJobStage::ReadProgressScalar;
                    return Ok(false);
                }
                self.reserve_lane += 1;
            }
            Fem3dVisualJobStage::ReadProgressScalar => {
                if solver.freshness != self.freshness {
                    return Err(b"fem3d.visual-solver-view-stale".to_vec());
                }
                match self.scalar_cursor {
                    0 => {
                        let _ = solver.state;
                    }
                    1 => {
                        let _ = solver.residual_norm;
                    }
                    2 => {
                        let _ = solver.tolerance;
                    }
                    3 => {
                        let _ = solver.completed;
                    }
                    4 => {
                        let _ = solver.total;
                    }
                    _ => {
                        self.order_input = 0;
                        self.order_slot = 0;
                        self.stage = Fem3dVisualJobStage::OrderRegionKey;
                        return Ok(false);
                    }
                }
                self.scalar_cursor += 1;
            }
            Fem3dVisualJobStage::OrderRegionKey => {
                if self.order_region_one(doc)? {
                    self.advance(Fem3dVisualJobStage::BuildRegion);
                }
            }
            Fem3dVisualJobStage::BuildRegion => {
                let Some(index) = self.region_order.as_ref().and_then(|order| order.get(self.cursor)) else {
                    self.order_input = 0;
                    self.order_slot = 0;
                    self.advance(Fem3dVisualJobStage::OrderElementKey);
                    return Ok(false);
                };
                let solid = &doc.solids[index];
                if let Some(point) = solid.outline.get(self.point_cursor) {
                    self.solid_sum[0] += point[0];
                    self.solid_sum[1] += point[1];
                    self.point_cursor += 1;
                    return Ok(false);
                }
                let divisor = self.point_cursor.max(1) as f64;
                let kind = if solid.layers == 1 { 1 } else { 2 };
                let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target("solid", &solid.id).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                self.push_item(1, [Some(&identity), Some(if kind == 1 { "tetrahedron" } else { "hexahedron" }), None, None], Fem3dVisualItemPayload { numbers: Self::instance_numbers(solid.axis.to_world(self.solid_sum[0] / divisor, self.solid_sum[1] / divisor, solid.base_z + solid.height * 0.5), [1.0, 1.0, solid.height]), number_len: 14, indexes: [kind, 0, 0, 0, 0, 0, 0, 0], index_len: 1, flags: 1 })?;
                self.cursor += 1;
                self.point_cursor = 0;
                self.solid_sum = [0.0; 2];
            }
            Fem3dVisualJobStage::OrderElementKey => {
                if self.order_element_one(doc)? {
                    self.advance(Fem3dVisualJobStage::BuildMeshElement);
                }
            }
            Fem3dVisualJobStage::BuildMeshElement => {
                if self.item_phase == 0 {
                    if let Some(node) = (*doc.nodes).get(self.cursor) {
                        let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target("node", &node.id).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                        self.push_item(2 + self.cursor / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, [Some(&identity), None, None, None], Fem3dVisualItemPayload { numbers: Self::instance_numbers([node.x, node.y, node.z], [0.05; 3]), number_len: 14, indexes: [0; 8], index_len: 0, flags: 2 })?;
                        self.cursor += 1;
                    } else {
                        self.cursor = 0;
                        self.item_phase = 1;
                    }
                    return Ok(false);
                }
                let Some(index) = self.element_order.as_ref().and_then(|order| order.get(self.cursor)) else {
                    self.advance(Fem3dVisualJobStage::BuildAssemblyMark);
                    return Ok(false);
                };
                let element = &doc.elements[index];
                let (start, end) = Self::element_endpoints(element);
                if self.item_phase == 1 {
                    let Some(node) = (*doc.nodes).get(self.lookup_cursor) else { return Err(b"fem3d.visual-element-start".to_vec()) };
                    if node.id.as_str() == start {
                        self.endpoint_a = [node.x, node.y, node.z];
                        self.lookup_cursor = 0;
                        self.item_phase = 2;
                    } else {
                        self.lookup_cursor += 1;
                    }
                    return Ok(false);
                }
                if self.item_phase == 2 {
                    let Some(node) = (*doc.nodes).get(self.lookup_cursor) else { return Err(b"fem3d.visual-element-end".to_vec()) };
                    if node.id.as_str() == end {
                        self.endpoint_b = [node.x, node.y, node.z];
                        self.lookup_cursor = 0;
                        self.item_phase = 3;
                    } else {
                        self.lookup_cursor += 1;
                    }
                    return Ok(false);
                }
                let midpoint = [(self.endpoint_a[0] + self.endpoint_b[0]) * 0.5, (self.endpoint_a[1] + self.endpoint_b[1]) * 0.5, (self.endpoint_a[2] + self.endpoint_b[2]) * 0.5];
                let dx = self.endpoint_b[0] - self.endpoint_a[0];
                let dy = self.endpoint_b[1] - self.endpoint_a[1];
                let dz = self.endpoint_b[2] - self.endpoint_a[2];
                let length = (dx * dx + dy * dy + dz * dz).sqrt();
                let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target("element", element_id(element)).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                self.push_item(4 + self.cursor / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, [Some(&identity), None, None, None], Fem3dVisualItemPayload { numbers: Self::instance_numbers(midpoint, [0.05, 0.05, length]), number_len: 14, indexes: [0; 8], index_len: 0, flags: 3 })?;
                self.cursor += 1;
                self.item_phase = 1;
            }
            Fem3dVisualJobStage::BuildAssemblyMark => {
                let Some(index) = self.element_order.as_ref().and_then(|order| order.get(self.cursor)) else {
                    self.advance(Fem3dVisualJobStage::BuildLoadGlyph);
                    return Ok(false);
                };
                let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target("element", element_id(&doc.elements[index])).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                self.push_item(6 + self.cursor / WORLD3D_SNAPSHOT_PAGE_ITEM_CAPACITY, [Some(&identity), None, None, None], Fem3dVisualItemPayload { numbers: Self::instance_numbers([0.0; 3], [0.03; 3]), number_len: 14, indexes: [0; 8], index_len: 0, flags: 4 })?;
                self.cursor += 1;
            }
            Fem3dVisualJobStage::BuildLoadGlyph => {
                let Some(case) = doc.load_cases.get(self.load_case_cursor) else {
                    self.advance(Fem3dVisualJobStage::BuildSupportGlyph);
                    return Ok(false);
                };
                let Some(load) = case.loads.get(self.load_cursor) else {
                    self.load_case_cursor += 1;
                    self.load_cursor = 0;
                    return Ok(false);
                };
                let mut numbers = Self::instance_numbers([0.0, 0.0, 1.0], [0.03, 0.03, 0.3]);
                if let FemLoad::Face { solid_id, face, fx, fy, fz, .. } = load {
                    use semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::{Fem3dFaceAnchorCursor, LOAD_ARROW_LENGTH_3D, LOAD_ARROW_SHAFT_3D, quat_z_to};
                    if self.face_anchor.is_none() {
                        let Some(solid) = doc.solids.get(self.lookup_cursor) else { return Err(b"fem3d.visual-face-solid".to_vec()) };
                        if &solid.id != solid_id { self.lookup_cursor += 1; return Ok(false); }
                        self.face_anchor = Some(Fem3dFaceAnchorCursor::new(*face));
                        return Ok(false);
                    }
                    let solid = &doc.solids[self.lookup_cursor];
                    let Some(tip) = self.face_anchor.as_mut().expect("anchor cursor").step(solid) else { return Ok(false) };
                    let tip = tip.ok_or_else(|| b"fem3d.visual-face-anchor".to_vec())?;
                    let magnitude = (fx * fx + fy * fy + fz * fz).sqrt();
                    let direction = if magnitude > 1e-12 { [fx / magnitude, fy / magnitude, fz / magnitude] } else { [0.0, 0.0, -1.0] };
                    let base = [tip[0] - direction[0] * LOAD_ARROW_LENGTH_3D * 0.5, tip[1] - direction[1] * LOAD_ARROW_LENGTH_3D * 0.5, tip[2] - direction[2] * LOAD_ARROW_LENGTH_3D * 0.5];
                    numbers = Self::instance_numbers(base, [LOAD_ARROW_SHAFT_3D, LOAD_ARROW_SHAFT_3D, LOAD_ARROW_LENGTH_3D]);
                    numbers[3..7].copy_from_slice(&quat_z_to(direction));
                    self.face_anchor = None;
                    self.lookup_cursor = 0;
                }
                let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_load_target(&case.id, load_id(load)).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                self.push_item(8, [Some(&identity), None, None, None], Fem3dVisualItemPayload { numbers, number_len: 14, indexes: [0; 8], index_len: 0, flags: 5 })?;
                self.load_cursor += 1;
            }
            Fem3dVisualJobStage::BuildSupportGlyph => {
                let Some(support) = doc.supports.get(self.cursor) else {
                    self.advance(Fem3dVisualJobStage::BuildDisplacementEntry);
                    return Ok(false);
                };
                let point = if support.face.is_none() {
                    match (*doc.nodes).get(self.lookup_cursor) {
                        Some(node) if node.id.as_str() == support.node_id => Some([node.x, node.y, node.z]),
                        Some(_) => { self.lookup_cursor += 1; return Ok(false); }
                        None => None,
                    }
                } else {
                    if self.face_anchor.is_none() {
                        match doc.solids.get(self.lookup_cursor) {
                            Some(solid) if solid.id == support.face.solid_id => {
                                self.face_anchor = Some(semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::Fem3dFaceAnchorCursor::new(support.face.index));
                                return Ok(false);
                            }
                            Some(_) => { self.lookup_cursor += 1; return Ok(false); }
                            None => None,
                        }
                    } else {
                        let solid = &doc.solids[self.lookup_cursor];
                        let Some(point) = self.face_anchor.as_mut().expect("anchor cursor").step(solid) else { return Ok(false) };
                        point
                    }
                };
                let position = point.map_or([0.0; 3], |point| [point[0], point[1], point[2] - 0.05]);
                let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target("support", &support.id).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                self.push_item(9, [Some(&identity), None, None, None], Fem3dVisualItemPayload { numbers: Self::instance_numbers(position, [0.1; 3]), number_len: 14, indexes: [0; 8], index_len: 0, flags: 6 })?;
                self.lookup_cursor = 0;
                self.face_anchor = None;
                self.cursor += 1;
            }
            Fem3dVisualJobStage::BuildDisplacementEntry | Fem3dVisualJobStage::BuildResidualEntry | Fem3dVisualJobStage::BuildReactionEntry | Fem3dVisualJobStage::BuildContourEntry | Fem3dVisualJobStage::BuildModeEntry => {
                let Some(node) = (*doc.nodes).get(self.cursor) else {
                    let next = match self.stage {
                        Fem3dVisualJobStage::BuildDisplacementEntry => Fem3dVisualJobStage::BuildResidualEntry,
                        Fem3dVisualJobStage::BuildResidualEntry => Fem3dVisualJobStage::BuildReactionEntry,
                        Fem3dVisualJobStage::BuildReactionEntry => Fem3dVisualJobStage::BuildContourEntry,
                        Fem3dVisualJobStage::BuildContourEntry => Fem3dVisualJobStage::BuildModeEntry,
                        _ => Fem3dVisualJobStage::BuildLabelEntry,
                    };
                    self.advance(next);
                    return Ok(false);
                };
                let field = solver.scalar(self.cursor).ok_or_else(|| b"fem3d.visual-solver-field".to_vec())?;
                let (vector, scalar, flag) = match self.stage {
                    Fem3dVisualJobStage::BuildDisplacementEntry => (field.displacement, field.contour, 10),
                    Fem3dVisualJobStage::BuildResidualEntry => (field.residual, solver.residual_norm, 11),
                    Fem3dVisualJobStage::BuildReactionEntry => (field.reaction, field.contour, 12),
                    Fem3dVisualJobStage::BuildContourEntry => ([0.0; 3], field.contour, 13),
                    _ => (field.mode_shape, field.eigen_estimate, 14),
                };
                let identity = semio_s_artifact_fem_3d_scene::standards::v1::subsets::any::scene::fem3d_entity_target("node", &node.id).map_err(|_| b"fem3d.visual-identity".to_vec())?;
                self.push_item(Self::field_page(self.stage, self.cursor), [Some(&identity), None, None, None], Fem3dVisualItemPayload { numbers: Self::field_numbers(field, [node.x, node.y, node.z], vector, scalar), number_len: 14, indexes: [0; 8], index_len: 0, flags: flag })?;
                self.cursor += 1;
            }
            Fem3dVisualJobStage::BuildLabelEntry => {
                if self.cursor == 0 {
                    self.push_item(20, [Some("en"), Some(FEM3D_VISUAL_LABEL_EN), None, None], Fem3dVisualItemPayload { numbers: Self::progress_numbers(solver), number_len: 3, indexes: [solver.total as u32, solver.state as u32, 0, 0, 0, 0, 0, 0], index_len: 2, flags: 20 })?;
                    self.cursor = 1;
                } else if self.cursor == 1 {
                    self.push_item(20, [Some("de"), Some(FEM3D_VISUAL_LABEL_DE), None, None], Fem3dVisualItemPayload { numbers: Self::progress_numbers(solver), number_len: 3, indexes: [solver.total as u32, solver.state as u32, 0, 0, 0, 0, 0, 0], index_len: 2, flags: 20 })?;
                    self.cursor = 2;
                } else if self.cursor == 2 {
                    let header = World3dSnapshotItem::draw_header(semio_ui_scene::World3dSnapshotSpan { start: 0, len: 3 }, self.credit.draw_count, self.credit.draw_bytes, 0, 1, self.credit.draw_count, self.credit.draw_bytes).map_err(|_| b"fem3d.visual-draw-header".to_vec())?;
                    self.push_item(0, [Some("box"), None, None, None], Fem3dVisualItemPayload { numbers: header.numbers, number_len: header.number_len, indexes: header.indexes, index_len: header.index_len, flags: header.flags })?;
                    self.cursor = 3;
                } else {
                    self.advance(Fem3dVisualJobStage::SealPages);
                }
            }
            Fem3dVisualJobStage::SealPages => {
                if self.seal_cursor < FEM3D_VISUAL_PAGES {
                    self.pages[self.seal_cursor].as_mut().ok_or_else(|| b"fem3d.visual-seal-page".to_vec())?.seal().map_err(|_| b"fem3d.visual-seal-page".to_vec())?;
                    self.seal_cursor += 1;
                } else if self.admit_cursor < FEM3D_VISUAL_PAGES {
                    let page = self.pages[self.admit_cursor].take().ok_or_else(|| b"fem3d.visual-admit-page".to_vec())?;
                    let token = self.token.ok_or_else(|| b"fem3d.visual-page-token".to_vec())?;
                    if let Err(rejected) = world3d_snapshot_admit_page(token, page) {
                        self.pages[self.admit_cursor] = Some(rejected.page);
                        return Err(b"fem3d.visual-page-admission".to_vec());
                    }
                    self.admit_cursor += 1;
                } else {
                    self.stage = Fem3dVisualJobStage::ValidateFreshness;
                }
            }
            Fem3dVisualJobStage::ValidateFreshness => {
                if freshness != self.freshness || solver.freshness != self.freshness {
                    return Err(b"fem3d.visual-stale-before-publication".to_vec());
                }
                self.validated = true;
                self.stage = Fem3dVisualJobStage::PublishLease;
            }
            Fem3dVisualJobStage::PublishLease => {
                if !self.validated {
                    return Err(b"fem3d.visual-publication-without-freshness".to_vec());
                }
                let token = self.token.take().ok_or_else(|| b"fem3d.visual-page-token".to_vec())?;
                let snapshot = world3d_snapshot_seal(token).map_err(|_| b"fem3d.visual-page-seal".to_vec())?;
                self.complete = Some(Fem3dPageVisualLease { freshness, store: self.store.clone(), snapshot, close_started: false });
                self.stage = Fem3dVisualJobStage::RetireDisplacedLease;
            }
            Fem3dVisualJobStage::RetireDisplacedLease => {
                if self.region_order.take().is_some() {
                    if !backing.release(1, FEM3D_REGION_ORDER_BYTES) {
                        return Err(b"fem3d.visual-region-order-credit".to_vec());
                    }
                } else if self.element_order.take().is_some() {
                    if !backing.release(1, FEM3D_ELEMENT_ORDER_BYTES) {
                        return Err(b"fem3d.visual-element-order-credit".to_vec());
                    }
                } else {
                    self.stage = Fem3dVisualJobStage::Complete;
                }
            }
            Fem3dVisualJobStage::Complete => return Ok(true),
        }
        Ok(self.stage == Fem3dVisualJobStage::Complete)
    }

    pub fn take_complete(&mut self) -> Option<Fem3dPageVisualLease> {
        if self.stage == Fem3dVisualJobStage::Complete {
            self.complete.take()
        } else {
            None
        }
    }

    pub fn close_step(&mut self, maximum_bytes: usize) -> (bool, usize, usize) {
        if let Some(lease) = self.complete.as_mut() {
            let result = lease.close_step(maximum_bytes);
            if result.0 {
                self.complete = None;
                return (false, 1, 0);
            }
            return result;
        }
        if let Some(page) = self.pages.iter_mut().find(|page| page.is_some()) {
            if maximum_bytes < WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY {
                return (false, 0, 0);
            }
            *page = None;
            return (false, 1, WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY);
        }
        if let Some(token) = self.token {
            if maximum_bytes < WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY {
                return (false, 0, 0);
            }
            if !self.abort_started {
                if world3d_snapshot_abort_write(token).is_err() {
                    return (false, 0, 0);
                }
                self.abort_started = true;
                return (false, 1, 0);
            }
            match world3d_snapshot_abort_write_step(token) {
                Ok(true) => {
                    self.token = None;
                    return (false, 1, 0);
                }
                Ok(false) => return (false, 1, WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY),
                Err(_) if world3d_snapshot_write_terminal_is_empty(token) => {
                    self.token = None;
                    return (false, 1, 0);
                }
                Err(_) => return (false, 0, 0),
            }
        }
        if self.region_order.is_some() {
            if maximum_bytes < FEM3D_REGION_ORDER_BYTES {
                return (false, 0, 0);
            }
            self.region_order = None;
            return (false, 1, FEM3D_REGION_ORDER_BYTES);
        }
        if self.element_order.is_some() {
            if maximum_bytes < FEM3D_ELEMENT_ORDER_BYTES {
                return (false, 0, 0);
            }
            self.element_order = None;
            return (false, 1, FEM3D_ELEMENT_ORDER_BYTES);
        }
        (true, 0, 0)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.complete.is_none() && self.token.is_none() && self.pages.iter().all(Option::is_none) && self.region_order.is_none() && self.element_order.is_none()
    }
}

impl Drop for Fem3dPageVisualJob {
    fn drop(&mut self) {
        if let Some(lease) = self.complete.take() {
            drop(lease);
        }
        for page in self.pages.iter_mut().filter_map(Option::take) {
            if let Err(page) = world3d_snapshot_recover_page(&self.store, page) {
                std::mem::forget(page);
                panic!("FEM3D visual page recovery capacity");
            }
        }
        if let Some(token) = self.token.take() {
            let _ = world3d_snapshot_recover_write(token);
        }
        if let Some(order) = self.region_order.take() {
            assert!(std::thread::panicking()||(recover_fem3d_backing(Fem3dRecoveredBacking::RegionOrder(order.slots))), "FEM3D region order recovery capacity");
        }
        if let Some(order) = self.element_order.take() {
            assert!(std::thread::panicking()||(recover_fem3d_backing(Fem3dRecoveredBacking::ElementOrder(order.slots))), "FEM3D element order recovery capacity");
        }
        assert!(std::thread::panicking()||(self.terminal_is_empty()), "FEM3D visual candidate recovery handback was not shallow and exact");
    }
}
//#endregion 📦️PageVisualJob
