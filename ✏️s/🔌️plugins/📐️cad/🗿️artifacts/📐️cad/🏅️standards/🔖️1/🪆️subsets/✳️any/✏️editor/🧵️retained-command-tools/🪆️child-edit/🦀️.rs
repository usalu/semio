//! 🪆️ ONE retained work for every cad command that edits composed pane children: it decides the command's emit once (the pure dispatch of [`cad_retained_reduce`]), then proves the original parent, command and child sources once per existing child the emit touches and qualifies that child's prebuilt leaves with the issued authority, so the framework's retained child lane accepts them.

use super::add_object_work::{REFERENCE, invalid, quote, receipt};
use super::*;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    ErasedSnapshotRetirement, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep,
    RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{RetainedCloneSource, StagedSourceAdmission},
    retirement::controlled::ControlledRetirement,
};
use semio_plugin::app::{
    ChildEmitPreparation, MemberKeyRef,
    child_read::{
        ChildReadCursor, ChildReadStamp, ChildReadSourceCustody, OriginalChildMemberLookup,
        command::{OriginalChildEditorCommandAuthority, OriginalChildEditorCommandCursor},
        erase_child_admission_source,
    },
};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_model, cad_pane_model_slot};
use semio_s_artifact_stdio_semio_model::{
    editor::child_editor::{SEMIO_MODEL_CHILD_APPLY_MUTATIONS, SEMIO_MODEL_CHILD_READ, qualify_semio_model_prebuilt},
    schema::snapshot::SemioModelSnapshot,
};
use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};

type App = EditorApp<CadPlayApp>;
type Output = Emit<CadMutation, CadConfigMutation>;
type Parent = RetainedCloneSource<CadSnapshot, SnapshotRead<CadSnapshot>>;
const PARENT_SOURCE: usize = 0x434345;

const PREVIEW_QUALIFY: &[u8] = r#"{"en":"Confirming model edit","de":"Modellbearbeitung wird bestätigt"}"#.as_bytes();

/// 🏷️ Typed bilingual refusal codes of the child-edit work; their notices live in the cad fault notices.
pub const CAD_CHILD_EDIT_PANE_UNCOMPOSED: &str = "cad.child-edit.pane-uncomposed";
pub const CAD_CHILD_EDIT_CHILD_STALE: &str = "cad.child-edit.child-stale";
pub const CAD_CHILD_EDIT_AUTHORITY_REFUSED: &str = "cad.child-edit.authority-refused";

/// 📣️ The typed fault a refused child edit carries: its code and the `{pane}` its bilingual notice fills.
pub fn cad_child_edit_fault(code: &'static str, pane: CadPaneId) -> Fault {
    Fault::new(semio_framework_diagnostic::FaultOrigin::App, semio_framework_diagnostic::FaultCode::new(code), format!("{code}: the {} pane child cannot take this edit", pane.model_definition_id()))
        .with_param("pane", pane.model_definition_id())
}

fn refusal(code: &'static str, pane: CadPaneId) -> OriginalTurnFailure {
    cad_child_edit_fault(code, pane).into()
}

/// 🆔️ The original command's identity the child authority binds: its position in the retained tool table.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct CadChildEditCommand {
    tool: usize,
}

type CommandSource = RetainedCloneSource<CadChildEditCommand>;
type CommandStaging = StagedSourceAdmission<CadChildEditCommand, CadChildEditCommand>;

/// 🔐️ The one-shot owners of one child's qualification protocol; a finished row moves to the spent list and a fresh row is born for the next child.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct RowOwners {
    authority: Option<OriginalChildEditorCommandAuthority>,
    qualifier: Option<OriginalChildEditorCommandCursor>,
    child: ChildReadSourceCustody<SemioModelSnapshot>,
    lookup: Option<OriginalChildMemberLookup>,
    read_cursor: Option<ChildReadCursor>,
}

impl RowOwners {
    fn new() -> Self {
        Self { authority: None, qualifier: None, child: ChildReadSourceCustody::new(), lookup: None, read_cursor: None }
    }
}

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners {
    emit: Option<Output>,
    current: RowOwners,
    spent: Vec<RowOwners>,
    parent: Option<Parent>,
    original: Option<SnapshotRead<CadSnapshot>>,
    sealing: SnapshotReadSourceStaging<CadSnapshot>,
    command: Option<CommandSource>,
    staged: Option<CommandStaging>,
}

/// 🪆️ The retained child-edit work: `step` completes with the command's emit once every existing child it touches is qualified.
pub(in super::super) struct CadChildEditWork {
    tool_id: &'static str,
    owners: ControlledRetirement<Owners>,
    transient: Option<CadWorldWindowTransient>,
    reduced: bool,
    planned: bool,
    cursor: usize,
    qualified: bool,
    stamp: Option<ChildReadStamp>,
}

impl CadChildEditWork {
    pub(in super::super) fn new(tool_id: &'static str) -> Self {
        Self {
            tool_id,
            owners: ControlledRetirement::retain(Owners { emit: None, current: RowOwners::new(), spent: Vec::new(), parent: None, original: None, sealing: Default::default(), command: None, staged: None }),
            transient: None,
            reduced: false,
            planned: false,
            cursor: 0,
            qualified: false,
            stamp: None,
        }
    }

    fn address_of(preparation: &ChildEmitPreparation) -> Option<(CadPaneId, &'static str, String)> {
        let prefix = preparation.accepted_prefix().filter(|prefix| prefix.genesis.is_none())?;
        let pane = CadPaneId::all().into_iter().find(|pane| cad_pane_model_slot(*pane) == prefix.slot)?;
        Some((pane, cad_pane_model_slot(pane), prefix.child_id.clone()))
    }

    fn existing_children(emit: &Output) -> usize {
        emit.child_preparations.iter().filter(|preparation| preparation.accepted_prefix().is_some_and(|prefix| prefix.genesis.is_none())).count()
    }

    fn advance(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<Option<Output>, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(None);
        }
        let owners = self.owners.original_mut().ok_or_else(invalid)?;
        if owners.parent.is_none() || !owners.sealing.terminal_is_empty() {
            if owners.sealing.terminal_is_empty() {
                if let Some(original) = owners.original.take() {
                    let demand = quote(2 * size_of::<SnapshotRead<CadSnapshot>>(), 0);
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
                owners.original = input.snapshot_read.take_current(input.operation.generation, input.operation.canonical_base_revision, cx)?;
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
        let context = input.context.ok_or_else(invalid)?;
        if CAD_RETAINED_TOOL_IDS.get(command.get().tool) != Some(&self.tool_id) {
            return Err(invalid().into());
        }

        if !self.reduced {
            let demand = quote(2 * size_of::<Output>(), size_of::<Output>());
            if !cx.retained_work_can_enter(demand) { return Ok(None); }
            let original: Result<_, Fault> = cad_retained_reduce(input);
            let (emit, transient) = original.map_err(OriginalTurnFailure::from)?;
            owners.emit = Some(emit);
            self.transient = transient;
            self.reduced = true;
            cx.consume_retained(receipt(demand))?;
            cx.consume_fuel(1);
            return Ok(None);
        }
        let existing = Self::existing_children(owners.emit.as_ref().ok_or_else(invalid)?);
        if !self.planned {
            if existing == 0 {
                return Ok(owners.emit.take());
            }
            let bytes = existing * size_of::<RowOwners>();
            let demand = quote(0, bytes);
            if !cx.retained_work_can_enter(demand) { return Ok(None); }
            owners.spent.try_reserve_exact(existing).map_err(|_| invalid())?;
            self.planned = true;
            cx.consume_retained(receipt(demand))?;
            cx.consume_fuel(1);
            return Ok(None);
        }
        let emit = owners.emit.as_mut().ok_or_else(invalid)?;
        let Some(index) = (self.cursor..emit.child_preparations.len()).find(|index| emit.child_preparations.get(*index).is_some_and(|preparation| Self::address_of(preparation).is_some())) else {
            return Ok(owners.emit.take());
        };
        let (pane, slot, child_id) = Self::address_of(&emit.child_preparations[index]).ok_or_else(invalid)?;
        let Some(handle) = cad_pane_model(parent.get(), pane) else { return Err(refusal(CAD_CHILD_EDIT_PANE_UNCOMPOSED, pane)); };
        if handle.child_id != child_id {
            return Err(refusal(CAD_CHILD_EDIT_CHILD_STALE, pane));
        }
        let key = MemberKeyRef::root(slot, &handle.child_id);
        let row = &mut owners.current;

        if row.authority.is_some() {
            let qualify = ChildEmitPreparation::qualify_prebuilt_demand();
            let rearm = quote(2 * size_of::<RowOwners>(), 0);
            let demand = RetirementDemand { copy_bytes: qualify.copy_bytes + rearm.copy_bytes, depth: qualify.depth.max(rearm.depth), ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_fuel(1);
            let preparation = emit.child_preparations.get_mut(index).ok_or_else(invalid)?;
            match qualify_semio_model_prebuilt(preparation, &mut row.authority, cx.retained_grant()) {
                Ok(Some(progress)) => {
                    owners.spent.push(std::mem::replace(row, RowOwners::new()));
                    cx.consume_retained(RetainedCloneProgress { copied_items: progress.copied_items.max(1), copied_bytes: progress.copied_bytes + rearm.copy_bytes, ..progress })?;
                    self.cursor = index + 1;
                    self.qualified = false;
                    self.stamp = None;
                }
                Ok(None) => {}
                Err(_) => return Err(refusal(CAD_CHILD_EDIT_AUTHORITY_REFUSED, pane)),
            }
            return Ok(None);
        }
        if row.lookup.is_none() {
            let demand = OriginalChildMemberLookup::birth_demand();
            if cx.retained_work_can_enter(demand) {
                let (lookup, progress) = OriginalChildMemberLookup::admit(cx.retained_grant())?;
                row.lookup = Some(lookup);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
            }
            return Ok(None);
        }
        if row.read_cursor.is_none() {
            let demand = ChildReadCursor::birth_demand();
            if cx.retained_work_can_enter(demand) {
                let (cursor, progress) = ChildReadCursor::admit(cx.retained_grant())?;
                row.read_cursor = Some(cursor);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
            }
            return Ok(None);
        }
        if row.child.ready() && row.qualifier.is_none() {
            let demand = OriginalChildEditorCommandCursor::birth_demand();
            if cx.retained_work_can_enter(demand) {
                let (cursor, progress) = OriginalChildEditorCommandCursor::admit(cx.retained_grant())?;
                row.qualifier = Some(cursor);
                cx.consume_retained(progress)?;
                cx.consume_fuel(1);
            }
            return Ok(None);
        }
        let lookup = row.lookup.as_mut().ok_or_else(invalid)?;
        if !lookup.ready() {
            let demand = lookup.next_demand::<SemioModelSnapshot, _>(parent, &context.children, key, input.operation)?;
            if !cx.retained_work_can_enter(demand) { return Ok(None); }
            cx.consume_fuel(1);
            match SEMIO_MODEL_CHILD_READ.read_original(parent, &context.children, key, input.operation, lookup, cx.retained_grant()) {
                Ok(step) => cx.consume_retained(step.progress)?,
                Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
            }
            return Ok(None);
        }

        let original = erase_child_admission_source(parent, PARENT_SOURCE);
        let demand = lookup.quote_ready_receiving::<SemioModelSnapshot, _>(parent, &context.children, key, input.operation, |read| {
            if self.stamp.is_none() {
                row.read_cursor.as_ref().ok_or_else(invalid)?.next_demand(original, &REFERENCE, pane.index(), read, &SEMIO_MODEL_CHILD_READ.identity)
            } else if !row.child.ready() {
                row.child.next_admit_demand()
            } else if self.qualified {
                row.qualifier.as_ref().ok_or_else(invalid)?.take_authority_demand()
            } else {
                row.qualifier.as_ref().ok_or_else(invalid)?.next_demand()
            }
        })?;
        if !cx.retained_work_can_enter(demand) { return Ok(None); }
        let loan = lookup.borrow_ready_demand::<SemioModelSnapshot>();
        let turn = lookup.borrow_ready::<SemioModelSnapshot, _>(parent, &context.children, key, input.operation, cx.retained_grant());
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
                let cursor = row.read_cursor.as_mut().ok_or_else(invalid)?;
                let advance = SEMIO_MODEL_CHILD_READ.qualify(original, &REFERENCE, pane.index(), &read, cursor, effect)?;
                self.stamp = advance.stamp;
                return Ok(advance.progress);
            };
            if !row.child.ready() {
                return Ok(SEMIO_MODEL_CHILD_READ.admit_original_source(&read, stamp, &mut row.child, effect)?.progress());
            }
            let cursor = row.qualifier.as_mut().ok_or_else(invalid)?;
            if self.qualified {
                let advance = cursor.take_authority(&row.child, &read, effect)?;
                if advance.authority.is_some() { row.authority = advance.authority; }
                return Ok(advance.progress);
            }
            let advance = SEMIO_MODEL_CHILD_APPLY_MUTATIONS.qualify_original(parent.project(PARENT_SOURCE, |value| value), command, stamp, &read, cursor, effect)?;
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
}

impl ArtifactCommandWork<App> for CadChildEditWork {
    fn tool_id(&self) -> &'static str { self.tool_id }

    fn receive_original_command(&mut self, command: &mut CadCommand, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let tool = CAD_RETAINED_TOOL_IDS.iter().position(|id| *id == command.command_id()).ok_or_else(invalid)?;
        let owners = self.owners.original_mut().ok_or_else(invalid)?;
        if owners.command.is_some() && owners.staged.is_none() { return Ok(true); }
        let demand = match owners.staged.as_ref() {
            Some(staged) => {
                if cx.fuel_remaining() < staged.next_owned_work_demand()? { return Ok(false); }
                staged.next_owned_demand()?
            }
            None => quote(size_of::<CadChildEditCommand>() + size_of::<Option<CommandStaging>>(), 0),
        };
        if !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneProgress, ValueError> {
            if let Some(staged) = owners.staged.as_mut() {
                let step = staged.advance_owned(&mut owners.command, effect).result?;
                if staged.terminal_is_empty() { owners.staged = None; }
                return Ok(step.progress());
            } else if effect.performed(1)? {
                owners.staged = Some(StagedSourceAdmission::owned(CadChildEditCommand { tool }));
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

    fn extent(&self, command: &CadCommand, snapshot: &CadSnapshot, interaction: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        cad_retained_extent(command, snapshot, interaction)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        for _ in 0..64 {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            if let Some(emit) = self.advance(input, cx)? {
                let view = input.context.and_then(|context| context.view_state.as_deref()).filter(|view| view.window_id.is_some());
                return Ok(match (self.transient.take(), view) {
                    (Some(transient), Some(view)) => ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { window_transient: vec![window_transient::addressed(view, transient).map_err(OriginalTurnFailure::from)?], ..Default::default() } },
                    _ => ArtifactCommandWorkStep::Complete(emit),
                });
            }
            if cx.should_yield() || cx.is_cancelled() || before == (cx.fuel_remaining(), cx.retained_progress()) { break; }
        }
        Ok(ArtifactCommandWorkStep::Pending { stage: "cad-child-edit", preview: PREVIEW_QUALIFY })
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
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

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.owners.next_demand(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.depth) }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}
