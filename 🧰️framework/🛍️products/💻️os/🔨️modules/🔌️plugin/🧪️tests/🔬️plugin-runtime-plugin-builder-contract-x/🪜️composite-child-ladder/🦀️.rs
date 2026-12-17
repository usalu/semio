/// 🪜️ The stepped read, qualify and take-authority ladder a `compositeEdit` of an EXISTING member runs: the product refuses an unqualified edit of a declared child, so this job proves its original command, parent and child sources exactly like the cad add-object job does.
mod composite_child_ladder {
    use super::*;
    use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
    use semio_framework_value::{
        ErasedSnapshotRetirement, RetainedWorkOutcome, RetainedWorkPoll,
        retained_clone::{RetainedCloneSource, StagedSourceAdmission},
        retirement::controlled::ControlledRetirement,
    };
    use semio_plugin_decl_views::child_view::{
        MemberKeyRef,
        child_editor::{registration::ChildEditorRegistration, source::ChildEditorCapability},
        child_read::{
            ChildAdmissionSource, ChildReadCapability, ChildReadCursor, ChildReadReference, ChildReadReferenceAdvance, ChildReadReferenceLenderV1, ChildReadRegistration,
            ChildReadSourceCustody, ChildReadStamp, OriginalChildMemberLookup,
            command::{OriginalChildEditorCommandAuthority, OriginalChildEditorCommandCursor},
            erase_child_admission_source,
        },
    };
    use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};

    type Parent = RetainedCloneSource<TestSnapshot, SnapshotRead<TestSnapshot>>;
    const PARENT_SOURCE: usize = 0x54_45_53_54;
    const CHILD_DIALECT: (&str, &str, &str) = ("s.test.child", "native", "*");
    static REFERENCE: SlotReference = SlotReference;
    static CHILD_READ: ChildReadRegistration<TestSnapshot> = ChildReadRegistration::new(ChildReadCapability { artifact_kind: CHILD_DIALECT.0, standard: CHILD_DIALECT.1, subset: CHILD_DIALECT.2 });
    static CHILD_EDIT: ChildEditorRegistration<TestSnapshot> = ChildEditorRegistration::new(ChildEditorCapability { artifact_kind: CHILD_DIALECT.0, standard: CHILD_DIALECT.1, subset: CHILD_DIALECT.2, editor_id: "s.test@v1#editor", command_id: "compositeEdit" });

    #[derive(semio_framework_value::RetireOwned)]
    #[value(send_only)]
    struct EditCommand { value: i32 }

    fn invalid() -> ValueError {
        ValueError::invariant("composite edit requires the original command and its current parent source")
    }

    fn quote(copy_bytes: usize, capacity_bytes: usize) -> RetirementDemand {
        RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }
    }

    fn receipt(demand: RetirementDemand) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() }
    }

    struct SlotReference;
    impl ChildReadReferenceLenderV1 for SlotReference {
        fn demand(&self, _: usize) -> RetirementDemand {
            quote(2 * size_of::<RetainedWorkOutcome<ChildReadReferenceAdvance<'static>>>(), 0)
        }

        fn read<'a>(&self, parent: ChildAdmissionSource<'a>, ordinal: usize, grant: RetainedCloneGrant) -> RetainedWorkOutcome<ChildReadReferenceAdvance<'a>> {
            let demand = self.demand(ordinal);
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return RetainedWorkOutcome { result: Ok(ChildReadReferenceAdvance { progress: Default::default(), done: false, reference: None }), work: 0 };
            }
            let progress = receipt(demand);
            let result = (|| {
                let snapshot = parent.get().downcast_ref::<TestSnapshot>().ok_or_else(invalid)?;
                let handle = snapshot.slot.get(ordinal).ok_or_else(invalid)?;
                let reference = ChildReadReference {
                    parent_identity: snapshot as *const _ as usize,
                    identity: handle as *const _ as usize,
                    owner: "",
                    slot: "slot",
                    child_id: &handle.child_id,
                    artifact_id: &handle.target.artifact_id,
                    artifact_kind: &handle.target.dialect.artifact_kind,
                    standard: &handle.target.dialect.standard,
                    subset: &handle.target.dialect.subset,
                };
                Ok(ChildReadReferenceAdvance { progress, done: true, reference: Some(reference) })
            })().map_err(|error: ValueError| error.with_retained_progress(progress));
            RetainedWorkOutcome { result, work: 1 }
        }
    }

    #[derive(semio_framework_value::RetireOwned)]
    #[value(send_only)]
    struct Owners {
        preparation: Option<ChildEmitPreparation>,
        mutation: Option<TestMutation>,
        authority: Option<OriginalChildEditorCommandAuthority>,
        qualifier: Option<OriginalChildEditorCommandCursor>,
        child: ChildReadSourceCustody<TestSnapshot>,
        lookup: Option<OriginalChildMemberLookup>,
        read_cursor: Option<ChildReadCursor>,
        parent: Option<Parent>,
        original: Option<SnapshotRead<TestSnapshot>>,
        sealing: SnapshotReadSourceStaging<TestSnapshot>,
        command: Option<RetainedCloneSource<EditCommand>>,
        staged: Option<StagedSourceAdmission<EditCommand, EditCommand>>,
    }

    pub struct CompositeEditLadder {
        owners: ControlledRetirement<Owners>,
        qualified: bool,
        stamp: Option<ChildReadStamp>,
    }

    /// 🎯️ The address and value of the one existing member this edit changes.
    #[derive(Clone, Copy)]
    pub struct CompositeEditTarget<'a> {
        pub slot: &'a str,
        pub child_id: &'a str,
        pub value: i32,
    }

    impl CompositeEditLadder {
        pub fn new() -> Self {
            Self {
                owners: ControlledRetirement::retain(Owners {
                    preparation: None, mutation: None, authority: None, qualifier: None,
                    child: ChildReadSourceCustody::new(), lookup: None, read_cursor: None,
                    parent: None, original: None, sealing: Default::default(), command: None, staged: None,
                }),
                qualified: false,
                stamp: None,
            }
        }

        fn receive(&mut self, value: i32, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
            let owners = self.owners.original_mut().ok_or_else(invalid)?;
            if owners.command.is_some() && owners.staged.is_none() { return Ok(true); }
            let demand = match owners.staged.as_ref() {
                Some(staged) => {
                    if cx.fuel_remaining() < staged.next_owned_work_demand()? { return Ok(false); }
                    staged.next_owned_demand()?
                }
                None => quote(size_of::<EditCommand>() + size_of::<Option<StagedSourceAdmission<EditCommand, EditCommand>>>(), 0),
            };
            if !cx.retained_work_can_enter(demand) { return Ok(false); }
            let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneProgress, ValueError> {
                if let Some(staged) = owners.staged.as_mut() {
                    let step = staged.advance_owned(&mut owners.command, effect).result?;
                    if staged.terminal_is_empty() { owners.staged = None; }
                    return Ok(step.progress());
                } else if effect.performed(1)? {
                    owners.staged = Some(StagedSourceAdmission::owned(EditCommand { value }));
                    return Ok(receipt(demand));
                }
                Ok(RetainedCloneProgress::default())
            })? else { return Ok(false); };
            cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
            match result {
                Ok(progress) => cx.consume_retained(progress)?,
                Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
            }
            Ok(owners.command.is_some() && owners.staged.is_none())
        }

        /// 🪜️ Advances the ladder one funded rung per call and answers the qualified preparation once the original authority is issued.
        pub fn advance(&mut self, source: &mut Option<SnapshotRead<TestSnapshot>>, children: &ChildContentView, operation: &AppOperationContext, target: CompositeEditTarget<'_>, cx: &mut StepContext<'_>) -> Result<Option<ChildEmitPreparation>, OriginalTurnFailure> {
            self.advance_prebuilt(source, children, operation, target, &mut None, cx)
        }

        pub fn advance_prebuilt(&mut self, source: &mut Option<SnapshotRead<TestSnapshot>>, children: &ChildContentView, operation: &AppOperationContext, target: CompositeEditTarget<'_>, prebuilt: &mut Option<ChildEmitPreparation>, cx: &mut StepContext<'_>) -> Result<Option<ChildEmitPreparation>, OriginalTurnFailure> {
            for _ in 0..64 {
                let before = (cx.fuel_remaining(), cx.retained_progress());
                if let Some(preparation) = self.rung(source, children, operation, target, prebuilt, cx)? { return Ok(Some(preparation)); }
                if cx.should_yield() || cx.is_cancelled() || before == (cx.fuel_remaining(), cx.retained_progress()) { break; }
            }
            Ok(None)
        }

        fn rung(&mut self, source: &mut Option<SnapshotRead<TestSnapshot>>, children: &ChildContentView, operation: &AppOperationContext, target: CompositeEditTarget<'_>, prebuilt: &mut Option<ChildEmitPreparation>, cx: &mut StepContext<'_>) -> Result<Option<ChildEmitPreparation>, OriginalTurnFailure> {
            if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
            if !self.receive(target.value, cx)? { return Ok(None); }
            let owners = self.owners.original_mut().ok_or_else(invalid)?;
            if owners.parent.is_none() || !owners.sealing.terminal_is_empty() {
                if owners.sealing.terminal_is_empty() {
                    if let Some(original) = owners.original.take() {
                        let demand = quote(2 * size_of::<SnapshotRead<TestSnapshot>>(), 0);
                        if !cx.retained_work_can_enter(demand) {
                            owners.original = Some(original);
                            return Ok(None);
                        }
                        cx.consume_retained(receipt(demand))?;
                        cx.consume_fuel(1);
                        if let Err((error, original)) = owners.sealing.begin(original) {
                            owners.original = Some(original);
                            return Err(error.into());
                        }
                        return Ok(None);
                    }
                    let grant = cx.retained_grant();
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
                    owners.original = Some(source.take().ok_or_else(invalid)?);
                    return Ok(None);
                }
                let demand = owners.sealing.next_demand()?;
                if !cx.retained_work_can_enter(demand) { return Ok(None); }
                if let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| owners.sealing.step(&mut owners.parent, effect))? {
                    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                    match turn.result {
                        Ok(step) => cx.consume_retained(step.progress())?,
                        Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
                    }
                }
                return Ok(None);
            }
            let parent = owners.parent.as_ref().ok_or_else(invalid)?.try_borrow()?;
            let command = owners.command.as_ref().ok_or_else(invalid)?.try_borrow()?;
            let ordinal = parent.get().slot.iter().position(|child| child.child_id == target.child_id).ok_or_else(invalid)?;
            let key = MemberKeyRef::root(target.slot, target.child_id);

            if owners.preparation.is_some() {
                let demand = quote(2 * size_of::<ChildEmitPreparation>(), size_of::<ChildEmitPreparation>());
                if !cx.retained_work_can_enter(demand) { return Ok(None); }
                cx.consume_retained(receipt(demand))?;
                cx.consume_fuel(1);
                return Ok(owners.preparation.take());
            }
            if owners.authority.is_some() {
                if let Some(built) = prebuilt.as_mut() {
                    if !built.matches_source::<TestMutation>(target.slot, target.child_id, usize::MAX) { return Err(invalid().into()); }
                    let demand = ChildEmitPreparation::qualify_prebuilt_demand();
                    if !cx.retained_work_can_enter(demand) { return Ok(None); }
                    if owners.authority.as_ref().and_then(OriginalChildEditorCommandAuthority::stamp).is_none_or(|stamp| stamp.capability_identity() != &CHILD_EDIT.identity as *const _ as usize) { return Err(invalid().into()); }
                    let progress = built.qualify_prebuilt::<TestMutation>(&mut owners.authority, cx.retained_grant())?.ok_or_else(invalid)?;
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                    return Ok(prebuilt.take());
                }
                if owners.mutation.is_none() {
                    let demand = quote(size_of::<TestMutation>(), 0);
                    if !cx.retained_work_can_enter(demand) { return Ok(None); }
                    owners.mutation = Some(TestMutation::SetCount(SetCount { value: target.value }));
                    cx.consume_retained(receipt(demand))?;
                    cx.consume_fuel(1);
                    return Ok(None);
                }
                let demand = ChildEmitPreparation::owned_qualified_birth_demand::<TestMutation>(target.slot.len(), target.child_id.len())?;
                if !cx.retained_work_can_enter(demand) { return Ok(None); }
                cx.consume_fuel(1);
                if owners.authority.as_ref().and_then(OriginalChildEditorCommandAuthority::stamp).is_none_or(|stamp| stamp.capability_identity() != &CHILD_EDIT.identity as *const _ as usize) {
                    return Err(ValueError::invariant("composite edit requires the original authority issued for its own editor capability").into());
                }
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), ChildEmitPreparation::qualify_prebuilt_demand()) { return Ok(None); }
                let mut built = ChildEmitPreparation::of_owned::<TestSnapshot, TestMutation>(target.slot, target.child_id, owners.mutation.take().into_iter().collect());
                match built.qualify_prebuilt::<TestMutation>(&mut owners.authority, cx.retained_grant()) {
                    Ok(Some(progress)) => {
                        assert!(owners.authority.is_none(), "the issued authority moves into the prebuilt preparation");
                        owners.preparation = Some(built);
                        cx.consume_retained(progress)?;
                    }
                    Ok(None) => unreachable!("the grant was checked against the quote"),
                    Err(error) => {
                        owners.preparation = Some(built);
                        return Err(OriginalTurnFailure::debit_original(error, cx));
                    }
                }
                return Ok(None);
            }
            if owners.lookup.is_none() {
                let demand = OriginalChildMemberLookup::birth_demand();
                if cx.retained_work_can_enter(demand) {
                    let (lookup, progress) = OriginalChildMemberLookup::admit(cx.retained_grant())?;
                    owners.lookup = Some(lookup);
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                }
                return Ok(None);
            }
            if owners.read_cursor.is_none() {
                let demand = ChildReadCursor::birth_demand();
                if cx.retained_work_can_enter(demand) {
                    let (cursor, progress) = ChildReadCursor::admit(cx.retained_grant())?;
                    owners.read_cursor = Some(cursor);
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                }
                return Ok(None);
            }
            if owners.child.ready() && owners.qualifier.is_none() {
                let demand = OriginalChildEditorCommandCursor::birth_demand();
                if cx.retained_work_can_enter(demand) {
                    let (cursor, progress) = OriginalChildEditorCommandCursor::admit(cx.retained_grant())?;
                    owners.qualifier = Some(cursor);
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                }
                return Ok(None);
            }
            let lookup = owners.lookup.as_mut().ok_or_else(invalid)?;
            if !lookup.ready() {
                let demand = lookup.next_demand::<TestSnapshot, _>(parent, children, key, operation)?;
                if !cx.retained_work_can_enter(demand) { return Ok(None); }
                cx.consume_fuel(1);
                match CHILD_READ.read_original(parent, children, key, operation, lookup, cx.retained_grant()) {
                    Ok(step) => cx.consume_retained(step.progress)?,
                    Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
                }
                return Ok(None);
            }

            let original = erase_child_admission_source(parent, PARENT_SOURCE);
            let demand = lookup.quote_ready_receiving::<TestSnapshot, _>(parent, children, key, operation, |read| {
                if self.stamp.is_none() {
                    owners.read_cursor.as_ref().ok_or_else(invalid)?.next_demand(original, &REFERENCE, ordinal, read, &CHILD_READ.identity)
                } else if !owners.child.ready() {
                    owners.child.next_admit_demand()
                } else if self.qualified {
                    owners.qualifier.as_ref().ok_or_else(invalid)?.take_authority_demand()
                } else {
                    owners.qualifier.as_ref().ok_or_else(invalid)?.next_demand()
                }
            })?;
            if !cx.retained_work_can_enter(demand) { return Ok(None); }
            let loan = lookup.borrow_ready_demand::<TestSnapshot>();
            let turn = lookup.borrow_ready::<TestSnapshot, _>(parent, children, key, operation, cx.retained_grant());
            let borrowed = match turn.result {
                Ok(borrowed) => borrowed,
                Err(error) => {
                    cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
                    return Err(OriginalTurnFailure::debit_original(error, cx));
                }
            };
            let read = borrowed.read.ok_or_else(invalid)?;
            let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - loan.copy_bytes, ..cx.retained_grant() };
            let result = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneProgress, ValueError> {
                let Some(stamp) = self.stamp.as_ref() else {
                    let cursor = owners.read_cursor.as_mut().ok_or_else(invalid)?;
                    let advance = CHILD_READ.qualify(original, &REFERENCE, ordinal, &read, cursor, effect)?;
                    self.stamp = advance.stamp;
                    return Ok(advance.progress);
                };
                if !owners.child.ready() {
                    return Ok(CHILD_READ.admit_original_source(&read, stamp, &mut owners.child, effect)?.progress());
                }
                let cursor = owners.qualifier.as_mut().ok_or_else(invalid)?;
                if self.qualified {
                    let advance = cursor.take_authority(&owners.child, &read, effect)?;
                    if advance.authority.is_some() { owners.authority = advance.authority; }
                    return Ok(advance.progress);
                }
                let advance = CHILD_EDIT.qualify_original(parent.project(PARENT_SOURCE, |value| value), command, stamp, &read, cursor, effect)?;
                self.qualified = advance.stamp.is_some();
                Ok(advance.progress)
            })?;
            let Some((result, work)) = result else {
                cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
                cx.consume_retained(borrowed.progress)?;
                return Ok(None);
            };
            cx.consume_fuel(u64::try_from(work.max(turn.work)).unwrap_or(u64::MAX));
            let combine = |progress: RetainedCloneProgress| RetainedCloneProgress {
                copied_items: progress.copied_items.max(borrowed.progress.copied_items),
                copied_bytes: progress.copied_bytes + borrowed.progress.copied_bytes,
                retained_capacity_bytes: progress.retained_capacity_bytes + borrowed.progress.retained_capacity_bytes,
                released_bytes: progress.released_bytes + borrowed.progress.released_bytes,
            };
            match result {
                Ok(progress) => cx.consume_retained(combine(progress))?,
                Err(error) => {
                    let progress = combine(error.retained_progress());
                    return Err(OriginalTurnFailure::debit_original(error.with_retained_progress(progress), cx));
                }
            }
            Ok(None)
        }

        pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.owners.next_demand(body) }

        pub fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }

        pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.owners.next_demand(body)?;
            let birth = self.owners.requires_original_birth();
            let controlled = ErasedSnapshotRetirement::requires_original_control(&self.owners);
            if !birth && !controlled {
                return semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect));
            }
            let pending = || InteractiveJobCloseStep::Pending { progress: Default::default() };
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(pending()); }
            let grant = cx.retained_grant();
            let Some((polled, _)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|native| native.with_original_close(|original| Ok::<_, ValueError>(
                if birth { self.owners.step_original_birth(original, grant) }
                else { ErasedSnapshotRetirement::close_original_step(&mut self.owners, original, body, effect) }
            ))))? else { return Ok(pending()); };
            let turn = match polled? {
                RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                RetainedWorkPoll::Complete(turn) => turn,
            };
            let progress = semio_framework_job::receive_original_retained_work(cx, turn)?.progress();
            Ok(if self.owners.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
        }
    }
}
pub use composite_child_ladder::{CompositeEditLadder, CompositeEditTarget};
