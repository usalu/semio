//! 🪆️ Proves the original parent, command and published child of one working-graph edit, so its prebuilt child preparation is
//! admitted as an edit of exactly the member the command read.

use crate::standards::v1::subsets::any::content::WORKING_CHILD_SLOT;
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    ErasedSnapshotRetirement, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneSource, StagedSourceAdmission, retained_clone_grant_admits},
    retirement::controlled::ControlledRetirement,
};
use semio_plugin::app::{
    ArtifactApp, ChildContentView, ChildEmitPreparation, MemberKeyRef,
    child_read::{
        ChildAdmissionSource, ChildReadCursor, ChildReadReference, ChildReadReferenceAdvance, ChildReadReferenceLenderV1, ChildReadSourceCustody, ChildReadStamp, OriginalChildMemberLookup,
        command::{OriginalChildEditorCommandAuthority, OriginalChildEditorCommandCursor},
        erase_child_admission_source,
    },
};
use semio_plugin::retained_command::ArtifactCommandInputs;
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin, NoConfigMutation, NoDraftMutation};
use semio_s_artifact_stdio_semio_graph::editor::{SEMIO_GRAPH_CHILD_APPLY_MUTATIONS, SEMIO_GRAPH_CHILD_READ};
use semio_s_artifact_stdio_semio_graph::schema::mutations::SemioGraphMutation;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;
use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};

/// 📤️ What one document command of the rewriting editor emits.
pub type RewritingEmit = Emit<RewriteRuleMutation, NoConfigMutation, NoDraftMutation>;
type Command = super::TrinityRewritingCommand;

const PARENT_SOURCE: usize = 0x5257_5247;

fn invalid() -> ValueError {
    ValueError::invariant("a working-graph edit requires its original command and the published working graph")
}

fn changed() -> OriginalTurnFailure {
    Fault::new(FaultOrigin::App, FaultCode::new("trinity.rewriting.child-changed"), "the working graph changed while its edit was prepared").into()
}

fn quote(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn receipt(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() }
}

struct WorkingGraphReference;
static WORKING_GRAPH_REFERENCE: WorkingGraphReference = WorkingGraphReference;

impl ChildReadReferenceLenderV1 for WorkingGraphReference {
    fn demand(&self, _: usize) -> RetirementDemand {
        quote(2 * size_of::<RetainedWorkOutcome<ChildReadReferenceAdvance<'static>>>() + size_of::<usize>())
    }

    fn read<'a>(&self, parent: ChildAdmissionSource<'a>, ordinal: usize, grant: RetainedCloneGrant) -> RetainedWorkOutcome<ChildReadReferenceAdvance<'a>> {
        let demand = self.demand(ordinal);
        if !retained_clone_grant_admits(grant, demand) {
            return RetainedWorkOutcome { result: Ok(ChildReadReferenceAdvance { progress: Default::default(), done: false, reference: None }), work: 0 };
        }
        let progress = receipt(demand);
        let result = parent.get().downcast_ref::<RewritingSnapshot>().ok_or_else(|| invalid().with_retained_progress(progress)).map(|snapshot| {
            let handle = &snapshot.working_graph.content;
            let reference = (ordinal == 0).then_some(ChildReadReference {
                parent_identity: snapshot as *const _ as usize,
                identity: handle as *const _ as usize,
                owner: "",
                slot: WORKING_CHILD_SLOT,
                child_id: &handle.child_id,
                artifact_id: &handle.target.artifact_id,
                artifact_kind: &handle.target.dialect.artifact_kind,
                standard: &handle.target.dialect.standard,
                subset: &handle.target.dialect.subset,
            });
            ChildReadReferenceAdvance { progress, done: true, reference }
        });
        RetainedWorkOutcome { result, work: 1 }
    }
}

/// 🆔️ The identity the child authority binds to: the tool of the original command.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct OriginalTool {
    position: usize,
}

type ToolStaging = StagedSourceAdmission<OriginalTool, OriginalTool>;

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners {
    emit: Option<RewritingEmit>,
    authority: Option<OriginalChildEditorCommandAuthority>,
    qualifier: Option<OriginalChildEditorCommandCursor>,
    child: ChildReadSourceCustody<SemioGraphSnapshot>,
    read: Option<ChildReadCursor>,
    lookup: Option<OriginalChildMemberLookup>,
    parent: Option<RetainedCloneSource<RewritingSnapshot, SnapshotRead<RewritingSnapshot>>>,
    original: Option<SnapshotRead<RewritingSnapshot>>,
    sealing: SnapshotReadSourceStaging<RewritingSnapshot>,
    tool: Option<RetainedCloneSource<OriginalTool>>,
    staged: Option<ToolStaging>,
}

/// 🔐️ Holds one decided emit until the working-graph child it edits is qualified.
pub struct WorkingChildEdit {
    owners: ControlledRetirement<Owners>,
    qualified: bool,
    stamp: Option<ChildReadStamp>,
}

fn run_effect<'a, R>(cx: &mut StepContext<'a>, grant: RetainedCloneGrant, run: impl FnOnce(&mut StepContext<'a>, &mut RetainedAllocationEffect<'_>) -> R) -> Result<Option<(R, u128)>, ValueError> {
    if cx.original_source_turn_identity().is_some() { cx.with_original_source_effect(grant, run) } else { cx.with_original_effect(grant, run) }
}

fn fuel(work: u128) -> u64 {
    u64::try_from(work).unwrap_or(u64::MAX)
}

impl WorkingChildEdit {
    pub fn new() -> Self {
        Self {
            owners: ControlledRetirement::retain(Owners { emit: None, authority: None, qualifier: None, child: ChildReadSourceCustody::new(), read: None, lookup: None, parent: None, original: None, sealing: Default::default(), tool: None, staged: None }),
            qualified: false,
            stamp: None,
        }
    }

    /// 🔎️ Tells whether `emit` edits the published working graph; a genesis or a rule edit needs no proof.
    pub fn is_needed(emit: &RewritingEmit) -> bool {
        emit.child_preparations.iter().any(|preparation| preparation.accepted_prefix().is_some_and(|prefix| prefix.genesis.is_none()))
    }

    pub fn has_emit(&self) -> bool {
        self.owners.original().is_some_and(|owners| owners.emit.is_some())
    }

    pub fn supply(&mut self, emit: RewritingEmit) -> Result<(), OriginalTurnFailure> {
        self.owners.original_mut().ok_or_else(invalid)?.emit = Some(emit);
        Ok(())
    }

    /// 🏷️ Names the phase a waiting edit is in.
    pub fn stage(&self) -> &'static str {
        let Some(owners) = self.owners.original() else { return "rewriting-child-edit.closed" };
        match () {
            _ if owners.parent.is_none() => "rewriting-child-edit.parent",
            _ if owners.lookup.as_ref().is_none_or(|lookup| !lookup.ready()) => "rewriting-child-edit.lookup",
            _ if self.stamp.is_none() => "rewriting-child-edit.read",
            _ if !owners.child.ready() => "rewriting-child-edit.source",
            _ if !self.qualified => "rewriting-child-edit.command",
            _ => "rewriting-child-edit.authority",
        }
    }

    /// 📨️ Stages the tool of the original command as the source its authority binds to.
    pub fn receive_tool(&mut self, position: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(false);
        }
        let owners = self.owners.original_mut().ok_or_else(invalid)?;
        if owners.tool.is_some() && owners.staged.is_none() {
            return Ok(true);
        }
        let demand = match owners.staged.as_ref() {
            Some(staged) if cx.fuel_remaining() < staged.next_owned_work_demand()? => return Ok(false),
            Some(staged) => staged.next_owned_demand()?,
            None => quote(size_of::<OriginalTool>() + size_of::<Option<ToolStaging>>()),
        };
        if !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let Some((result, work)) = run_effect(cx, cx.retained_grant(), |_, effect| -> Result<RetainedCloneProgress, ValueError> {
            if let Some(staged) = owners.staged.as_mut() {
                let step = staged.advance_owned(&mut owners.tool, effect).result?;
                if staged.terminal_is_empty() {
                    owners.staged = None;
                }
                return Ok(step.progress());
            }
            if effect.performed(1)? {
                owners.staged = Some(StagedSourceAdmission::owned(OriginalTool { position }));
                return Ok(receipt(demand));
            }
            Ok(RetainedCloneProgress::default())
        })?
        else {
            return Ok(false);
        };
        cx.consume_fuel(fuel(work));
        match result {
            Ok(progress) => cx.consume_retained(progress)?,
            Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
        }
        Ok(owners.tool.is_some() && owners.staged.is_none())
    }

    /// ▶️ Advances the proof as far as this turn's grant reaches; the emit comes back once its child edit is qualified.
    pub fn advance<A: ArtifactApp<Command = Command, Snapshot = RewritingSnapshot>>(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<Option<RewritingEmit>, OriginalTurnFailure> {
        let children = &input.context.ok_or_else(invalid)?.children;
        for _ in 0..128 {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            if let Some(emit) = self.once(input, children, cx)? {
                return Ok(Some(emit));
            }
            if cx.should_yield() || cx.is_cancelled() || before == (cx.fuel_remaining(), cx.retained_progress()) {
                break;
            }
        }
        Ok(None)
    }

    fn once<A: ArtifactApp<Command = Command, Snapshot = RewritingSnapshot>>(&mut self, input: &ArtifactCommandInputs<'_, A>, children: &ChildContentView, cx: &mut StepContext<'_>) -> Result<Option<RewritingEmit>, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(None);
        }
        let owners = self.owners.original_mut().ok_or_else(invalid)?;
        if owners.parent.is_none() || !owners.sealing.terminal_is_empty() {
            if owners.sealing.terminal_is_empty() {
                let Some(original) = owners.original.take() else {
                    owners.original = input.snapshot_read.take_current(input.operation.generation, input.operation.canonical_base_revision, cx)?;
                    return Ok(None);
                };
                let demand = quote(2 * size_of::<SnapshotRead<RewritingSnapshot>>());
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
            if !cx.retained_work_can_enter(owners.sealing.next_demand()?) {
                return Ok(None);
            }
            if let Some((turn, work)) = run_effect(cx, cx.retained_grant(), |_, effect| owners.sealing.step(&mut owners.parent, effect))? {
                cx.consume_fuel(fuel(work));
                match turn.result {
                    Ok(step) => cx.consume_retained(step.progress())?,
                    Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
                }
            }
            return Ok(None);
        }
        let parent = owners.parent.as_ref().ok_or_else(invalid)?.try_borrow()?;
        let tool = owners.tool.as_ref().ok_or_else(invalid)?.try_borrow()?;
        let child_id = &parent.get().working_graph.content.child_id;
        let key = MemberKeyRef::root(WORKING_CHILD_SLOT, child_id);

        if owners.authority.is_some() {
            if !cx.retained_work_can_enter(ChildEmitPreparation::qualify_prebuilt_demand()) {
                return Ok(None);
            }
            let preparations = &mut owners.emit.as_mut().ok_or_else(invalid)?.child_preparations;
            let [preparation] = preparations.make_contiguous() else { return Err(invalid().into()) };
            if preparation.accepted_prefix().is_none_or(|prefix| prefix.slot != WORKING_CHILD_SLOT || prefix.child_id != *child_id) {
                return Err(changed());
            }
            cx.consume_fuel(1);
            return match preparation.qualify_prebuilt::<SemioGraphMutation>(&mut owners.authority, cx.retained_grant()) {
                Ok(Some(progress)) => {
                    cx.consume_retained(progress)?;
                    Ok(owners.emit.take())
                }
                Ok(None) => Ok(None),
                Err(error) => Err(OriginalTurnFailure::debit_original(error, cx)),
            };
        }
        if owners.lookup.is_none() {
            if cx.retained_work_can_enter(OriginalChildMemberLookup::birth_demand()) {
                let (lookup, progress) = OriginalChildMemberLookup::admit(cx.retained_grant())?;
                owners.lookup = Some(lookup);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
            }
            return Ok(None);
        }
        if owners.read.is_none() {
            if cx.retained_work_can_enter(ChildReadCursor::birth_demand()) {
                let (cursor, progress) = ChildReadCursor::admit(cx.retained_grant())?;
                owners.read = Some(cursor);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
            }
            return Ok(None);
        }
        if owners.child.ready() && owners.qualifier.is_none() {
            if cx.retained_work_can_enter(OriginalChildEditorCommandCursor::birth_demand()) {
                let (cursor, progress) = OriginalChildEditorCommandCursor::admit(cx.retained_grant())?;
                owners.qualifier = Some(cursor);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
            }
            return Ok(None);
        }
        let lookup = owners.lookup.as_mut().ok_or_else(invalid)?;
        if !lookup.ready() {
            if !cx.retained_work_can_enter(lookup.next_demand::<SemioGraphSnapshot, _>(parent, children, key, input.operation)?) {
                return Ok(None);
            }
            cx.consume_fuel(1);
            return match SEMIO_GRAPH_CHILD_READ.read_original(parent, children, key, input.operation, lookup, cx.retained_grant()) {
                Ok(step) => {
                    cx.consume_retained(step.progress)?;
                    Ok(None)
                }
                Err(error) => Err(OriginalTurnFailure::debit_original(error, cx)),
            };
        }
        let original = erase_child_admission_source(parent, PARENT_SOURCE);
        let demand = lookup.quote_ready_receiving::<SemioGraphSnapshot, _>(parent, children, key, input.operation, |read| {
            if self.stamp.is_none() {
                owners.read.as_ref().ok_or_else(invalid)?.next_demand(original, &WORKING_GRAPH_REFERENCE, 0, read, &SEMIO_GRAPH_CHILD_READ.identity)
            } else if !owners.child.ready() {
                owners.child.next_admit_demand()
            } else if self.qualified {
                owners.qualifier.as_ref().ok_or_else(invalid)?.take_authority_demand()
            } else {
                owners.qualifier.as_ref().ok_or_else(invalid)?.next_demand()
            }
        })?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(None);
        }
        let loan = lookup.borrow_ready_demand::<SemioGraphSnapshot>();
        let turn = lookup.borrow_ready::<SemioGraphSnapshot, _>(parent, children, key, input.operation, cx.retained_grant());
        let borrowed = match turn.result {
            Ok(borrowed) => borrowed,
            Err(error) => {
                cx.consume_fuel(fuel(turn.work));
                return Err(OriginalTurnFailure::debit_original(error, cx));
            }
        };
        let read = borrowed.read.ok_or_else(invalid)?;
        let grant = RetainedCloneGrant { maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - loan.copy_bytes, ..cx.retained_grant() };
        let result = run_effect(cx, grant, |_, effect| -> Result<RetainedCloneProgress, ValueError> {
            let Some(stamp) = self.stamp.as_ref() else {
                let advance = SEMIO_GRAPH_CHILD_READ.qualify(original, &WORKING_GRAPH_REFERENCE, 0, &read, owners.read.as_mut().ok_or_else(invalid)?, effect)?;
                self.stamp = advance.stamp;
                return Ok(advance.progress);
            };
            if !owners.child.ready() {
                return Ok(SEMIO_GRAPH_CHILD_READ.admit_original_source(&read, stamp, &mut owners.child, effect)?.progress());
            }
            let cursor = owners.qualifier.as_mut().ok_or_else(invalid)?;
            if self.qualified {
                let advance = cursor.take_authority(&owners.child, &read, effect)?;
                if advance.authority.is_some() {
                    owners.authority = advance.authority;
                }
                return Ok(advance.progress);
            }
            let advance = SEMIO_GRAPH_CHILD_APPLY_MUTATIONS.qualify_original(parent.project(PARENT_SOURCE, |value| value), tool, stamp, &read, cursor, effect)?;
            self.qualified = advance.stamp.is_some();
            Ok(advance.progress)
        })?;
        let Some((result, work)) = result else {
            cx.consume_fuel(fuel(turn.work));
            cx.consume_retained(borrowed.progress)?;
            return Ok(None);
        };
        cx.consume_fuel(fuel(work.max(turn.work)));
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

    pub fn next_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.owners.next_demand(body)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.owners.terminal_is_empty()
    }

    /// ♻️ Closes the held sources through their original issuer.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.owners.next_demand(body)?;
        let birth = self.owners.requires_original_birth();
        if !birth && !ErasedSnapshotRetirement::requires_original_control(&self.owners) {
            return if cx.original_source_turn_identity().is_some() {
                semio_framework_job::close_original_source_effect_step(cx, demand, |effect| self.owners.step(body, effect))
            } else {
                semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
            };
        }
        let pending = || InteractiveJobCloseStep::Pending { progress: Default::default() };
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) {
            return Ok(pending());
        }
        let grant = cx.retained_grant();
        let Some((polled, _)) = run_effect(cx, grant, |cx, effect| {
            cx.with_native_retirement(|native| {
                native.with_original_close(|original| {
                    Ok::<_, ValueError>(if birth { self.owners.step_original_birth(original, grant) } else { ErasedSnapshotRetirement::close_original_step(&mut self.owners, original, body, effect) })
                })
            })
        })?
        else {
            return Ok(pending());
        };
        let turn = match polled? {
            RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
            RetainedWorkPoll::Complete(turn) => turn,
        };
        let progress = semio_framework_job::receive_original_retained_work(cx, turn)?.progress();
        Ok(if self.owners.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }
}
