//! 🧵️ Original Store and page-command custody for page Drawing creation.
use std::mem::size_of;
use crate::{create_page_drawing::CreatePageDrawing, page_genesis::{PageDrawingCreation, PageDrawingInputsBirth}, store};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetirementDemand, ValueError, retained_clone::{RetainedCloneSource, StagedSourceAdmission}, retirement::controlled::ControlledRetirement};
use semio_plugin::{AppOperationContext, Emit, retained_command::ArtifactCommandSnapshotRead};
use semio_s_artifact_layout_layout_editor_commands_2::config::LayoutConfigMutation;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }

type Parent = RetainedCloneSource<LayoutSnapshot, SnapshotRead<LayoutSnapshot>>;
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners {
    command: Option<RetainedCloneSource<CreatePageDrawing>>,
    staged: Option<StagedSourceAdmission<CreatePageDrawing, CreatePageDrawing>>,
    original: Option<SnapshotRead<LayoutSnapshot>>,
    sealing: SnapshotReadSourceStaging<LayoutSnapshot>,
    parent: Option<Parent>,
    birth: Option<PageDrawingInputsBirth>,
    output: Option<Emit<LayoutMutation, LayoutConfigMutation>>,
}

/// 🪆️ Retains original command and Store sources through the atomic parent-child emission.
pub struct PageDrawingCreateWork {
    owners: ControlledRetirement<Owners>,
    creation: Option<PageDrawingCreation>,
    index: usize,
    page: Option<usize>,
}
impl PageDrawingCreateWork {
    pub fn new() -> Self { Self { owners: ControlledRetirement::retain(Owners { command: None, staged: None, original: None, sealing: Default::default(), parent: None, birth: None, output: None }), creation: None, index: 0, page: None } }
    /// 📨️ Transfers the original typed command into its sealed retained source.
    pub fn receive(&mut self, command: &mut CreatePageDrawing, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let owners = self.owners.original_mut().ok_or_else(|| invalid("page Drawing work is closing"))?;
        if owners.command.is_some() && owners.staged.is_none() { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if owners.staged.is_none() {
            let demand = fixed(size_of::<CreatePageDrawing>() + size_of::<Option<StagedSourceAdmission<CreatePageDrawing, CreatePageDrawing>>>());
            if !cx.retained_work_can_enter(demand) { return Ok(false); }
            let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<bool, ValueError> {
                if !effect.performed(1)? { return Ok(false); }
                owners.staged = Some(StagedSourceAdmission::owned(std::mem::take(command)));
                Ok(true)
            })? else { return Ok(false); };
            cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
            if result? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; }
            return Ok(false);
        }
        let staged = owners.staged.as_mut().unwrap();
        if !cx.retained_work_can_enter(staged.next_owned_demand()?) || cx.fuel_remaining() < staged.next_owned_work_demand()? { return Ok(false); }
        let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| staged.advance_owned(&mut owners.command, effect))? else { return Ok(false); };
        cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
        let progress = match turn.result { Ok(step) => step.progress(), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } };
        cx.consume_retained(progress)?;
        if staged.terminal_is_empty() { owners.staged = None; }
        Ok(owners.command.is_some() && owners.staged.is_none())
    }
    /// 📏️ Quotes the next Store, page lookup, input or creation stage.
    pub fn demand(&self, operation: &AppOperationContext) -> Result<RetirementDemand, ValueError> {
        let owners = self.owners.original().ok_or_else(|| invalid("page Drawing work is closing"))?;
        if owners.output.is_some() { return Ok(fixed(2 * size_of::<Option<Emit<LayoutMutation, LayoutConfigMutation>>>())); }
        if let Some(creation) = self.creation.as_ref() { return creation.next_demand(); }
        if let Some(birth) = owners.birth.as_ref() {
            let command = owners.command.as_ref().ok_or_else(|| invalid("page command is absent"))?.try_borrow()?;
            return birth.next_demand(command.project(0, |value| value.page_id.as_str()), operation);
        }
        if !owners.sealing.terminal_is_empty() { return owners.sealing.next_demand(); }
        if owners.parent.is_some() { return Ok(if self.page.is_some() { PageDrawingInputsBirth::birth_demand() } else { fixed(2 * size_of::<usize>() + 512) }); }
        if owners.original.is_some() { return Ok(fixed(2 * size_of::<Option<SnapshotRead<LayoutSnapshot>>>())); }
        Ok(fixed(size_of::<Option<SnapshotRead<LayoutSnapshot>>>()))
    }
    /// ⏩️ Advances the original Store pin, bounded page lookup and typed child creation.
    pub fn step(&mut self, read: &ArtifactCommandSnapshotRead<'_, LayoutSnapshot>, operation: &AppOperationContext, cx: &mut StepContext<'_>) -> Result<Option<Emit<LayoutMutation, LayoutConfigMutation>>, OriginalTurnFailure> {
        let demand = self.demand(operation)?;
        if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(None); }
        let owners = self.owners.original_mut().ok_or_else(|| invalid("page Drawing work is closing"))?;
        if owners.output.is_some() {
            let Some((paid, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| effect.performed(1))? else { return Ok(None); };
            cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
            if !paid? { return Ok(None); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            return Ok(owners.output.take());
        }
        if owners.parent.is_none() || !owners.sealing.terminal_is_empty() {
            if owners.original.is_some() {
                let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<bool, ValueError> {
                    if !effect.performed(1)? { return Ok(false); }
                    let original = owners.original.take().unwrap();
                    if let Err((error, original)) = owners.sealing.begin(original) { owners.original = Some(original); return Err(error); }
                    Ok(true)
                })? else { return Ok(None); };
                cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                if result? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; }
                return Ok(None);
            }
            if !owners.sealing.terminal_is_empty() {
                let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| owners.sealing.step(&mut owners.parent, effect))? else { return Ok(None); };
                cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                let progress = match turn.result { Ok(step) => step.progress(), Err(error) => { cx.consume_retained(error.retained_progress())?; return Err(error.into()); } };
                cx.consume_retained(progress)?;
                return Ok(None);
            }
            owners.original = read.take_current(operation.generation, operation.canonical_base_revision, cx)?;
            return Ok(None);
        }
        let parent = owners.parent.as_ref().unwrap().try_borrow()?;
        let command = owners.command.as_ref().ok_or_else(|| invalid("page command is absent"))?.try_borrow()?;
        let selected = command.project(0, |value| value.page_id.as_str());
        if self.page.is_none() {
            if selected.get().is_empty() || selected.get().len() > 256 { return Err(invalid("page Drawing requires a bounded page id").into()); }
            let page = parent.get().pages.get(self.index).ok_or_else(|| invalid("page Drawing target is absent"))?;
            let work = u64::try_from(page.id.len().min(256).max(selected.get().len()) + 1).unwrap_or(u64::MAX);
            if cx.fuel_remaining() < work { return Ok(None); }
            let Some((result, performed)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<Option<bool>, ValueError> {
                if !effect.performed(work)? { return Ok(None); }
                Ok(Some(page.id.len() == selected.get().len() && page.id == selected.get()))
            })? else { return Ok(None); };
            cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
            if let Some(found) = result? {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                if found { self.page = Some(self.index); } else { self.index += 1; }
            }
            return Ok(None);
        }
        if owners.birth.is_none() && self.creation.is_none() {
            PageDrawingInputsBirth::admit(parent, selected, self.page.unwrap(), operation, &mut owners.birth, cx)?;
            return Ok(None);
        }
        if self.creation.is_none() {
            owners.birth.as_mut().unwrap().advance(parent, selected, operation, &mut self.creation, cx)?;
            return Ok(None);
        }
        self.creation.as_mut().unwrap().advance(parent, selected, &mut owners.output, cx)?;
        Ok(None)
    }
    /// 📏️ Quotes the active creation or source retirement before cancellation.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(creation) = self.creation.as_ref() { return if creation.terminal_is_empty() { Ok(fixed(2 * size_of::<Option<PageDrawingCreation>>())) } else { creation.close_demand(body) }; }
        self.owners.next_demand(body)
    }
    /// ♻️ Returns all creation and original source owners under the caller’s close grant.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(creation) = self.creation.as_mut() {
            if !creation.terminal_is_empty() {
                return Ok(match creation.close_step(cx)? {
                    InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress },
                    pending => pending,
                });
            }
            let demand = fixed(2 * size_of::<Option<PageDrawingCreation>>());
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = (|| -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::RetirementPollExit> {
                    if !effect.performed(1)? { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); }
                    self.creation = None;
                    Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })();
                semio_framework_value::RetirementPollExit::settle(effect, result)
            });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.owners.next_demand(body)?;
        let birth = self.owners.requires_original_birth();
        let controlled = ErasedSnapshotRetirement::requires_original_control(&self.owners);
        if !birth && !controlled { return semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect)); }
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
        let grant = cx.retained_grant();
        let Some((polled, _)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|native| native.with_original_close(|original| Ok::<_, ValueError>(if birth { self.owners.step_original_birth(original, grant) } else { ErasedSnapshotRetirement::close_original_step(&mut self.owners, original, body, effect) }))))? else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
        let turn = match polled? { semio_framework_value::RetainedWorkPoll::Pending { work } => semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work }, semio_framework_value::RetainedWorkPoll::Complete(turn) => turn };
        let progress = semio_framework_job::receive_original_retained_work(cx, turn)?.progress();
        if self.owners.terminal_is_empty() { Ok(InteractiveJobCloseStep::Complete { progress }) } else { Ok(InteractiveJobCloseStep::Pending { progress }) }
    }
    pub fn terminal_is_empty(&self) -> bool { self.creation.is_none() && self.owners.terminal_is_empty() }
}
