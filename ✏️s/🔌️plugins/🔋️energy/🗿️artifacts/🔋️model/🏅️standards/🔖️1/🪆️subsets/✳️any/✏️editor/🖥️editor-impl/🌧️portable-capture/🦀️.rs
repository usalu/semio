//! 🌧️ Preserves the picked EPW source below its pinned Stdio document.
use crate::{mutations::{EnergyModelMutation, SetPortableWeather}, snapshot::portable_weather::{MAXIMUM_WEATHER_SOURCE_BYTES, PortableWeather}, store};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, paged::{PagedUtf8, PagedUtf8AppendCursor}, retirement::controlled::ControlledRetirement};
use semio_plugin::{FileActionSpec, NaturalFileDecodeCursor, NaturalFileDecodeFailure, NaturalFileDecodeOwner, NaturalFileDecodeProgress, NaturalFileDecodeStep, NaturalFilePagedRead, NaturalFilePagedSource, PluginLifecycleStep};
use std::mem::size_of;

#[path = "📝️stage.rs"]
mod stage;
use stage::Stage;

pub(super) const ACTION: &str = crate::editor_commands::CAPTURE_PORTABLE_WEATHER_ACTION_ID;
pub(super) const SPEC: FileActionSpec = FileActionSpec { action: ACTION, accept: ".epw", media_type: crate::editor_commands::CAPTURE_PORTABLE_WEATHER_MEDIA_TYPE, maximum_bytes: crate::editor_commands::CAPTURE_PORTABLE_WEATHER_MAXIMUM_BYTES };
const SNAPSHOT_PACK_MEDIA_TYPE: &str = "application/vnd.semio.pack";
const MAX_SNAPSHOT_PACK_BYTES: u64 = 32 * 1024 * 1024;
const MAX_ARGUMENT_BYTES: usize = 1024;
const APPEND_BODY: usize = 4096;
type Text = PagedUtf8<MAXIMUM_WEATHER_SOURCE_BYTES>;
type Mutations = Vec<EnergyModelMutation>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Read, Validate, CheckWeather, Append, CloseAppend, AllocateRows, PrepareRow, Publish, Done, Closing }

struct Capture {
    source: Option<NaturalFilePagedSource>,
    reader: Option<NaturalFilePagedRead>,
    link: ControlledRetirement<(store::ArtifactLink, store::ArtifactLink)>,
    text: ControlledRetirement<Text>,
    rows: ControlledRetirement<Mutations>,
    stage: Stage,
    validation: crate::session::PortableEpwAdmission,
    append: PagedUtf8AppendCursor,
    progress: NaturalFileDecodeProgress,
    extent: usize,
    phase: Phase,
}

fn invalid(message: &'static str) -> ValueError { ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, message) }
fn copy(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn receipt(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes }
}

fn action_link(bytes: &[u8]) -> Result<store::ArtifactLink, ValueError> {
    let options = store::PackDecodeOptions { limits: store::PackLimits {
        max_file_len: MAX_ARGUMENT_BYTES as u64, max_segment_len: MAX_ARGUMENT_BYTES as u64,
        max_symbols: 32, max_depth: 4, max_items: 32, max_total_alloc: 16 * 1024,
    }, ..Default::default() };
    let args = store::pack_rt::decode_wire_value_with_options(bytes, &options).map_err(|_| invalid("portable weather arguments have an invalid Pack"))?;
    let value = args.get("value").and_then(|value| value.as_str()).ok_or_else(|| invalid("portable weather needs an EPW address"))?;
    let hash = args.get("hash").and_then(|value| value.as_str()).filter(|hash| hash.len() == 64 && hash.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))).ok_or_else(|| invalid("portable weather needs a snapshot digest"))?;
    let size = args.get("size").and_then(|value| value.as_u64()).filter(|size| (1..=MAX_SNAPSHOT_PACK_BYTES).contains(size)).ok_or_else(|| invalid("portable weather snapshot extent is invalid"))?;
    let mut link = semio_s_artifact_energy_model_import::epw::weather_link(value).map_err(|_| invalid("portable weather address is not an EPW artifact"))?;
    if link.target.artifact_id.is_empty() || crate::session::EnergyWeatherSource::of(&link) != crate::session::EnergyWeatherSource::Linked {
        return Err(invalid("portable weather must address a personal EPW artifact"));
    }
    link.pin = store::LinkPin::Snapshot { blob: store::BlobRef { hash: hash.into(), size, media_type: SNAPSHOT_PACK_MEDIA_TYPE.into() } };
    Ok(link)
}

fn link_capacity(link: &store::ArtifactLink) -> usize {
    let target = &link.target;
    let pin = match &link.pin { store::LinkPin::Snapshot { blob } => blob.hash.capacity() + blob.media_type.capacity(), _ => 0 };
    target.artifact_id.capacity() + target.dialect.artifact_kind.capacity() + target.dialect.standard.capacity() + target.dialect.subset.capacity() + link.role.capacity() + pin
}

pub(super) fn admit(args: &[u8], source: &mut Option<NaturalFilePagedSource>, receiving: &mut Option<NaturalFileDecodeOwner<Mutations>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if receiving.is_some() || args.len() > MAX_ARGUMENT_BYTES { return Err(invalid("portable weather admission changed or exceeded its arguments").into()); }
    let extent = source.as_ref().and_then(|source| source.original()).map(|source| source.len()).filter(|size| (1..=MAXIMUM_WEATHER_SOURCE_BYTES).contains(size)).ok_or_else(|| invalid("portable weather file exceeds its admitted extent"))?;
    let frame = size_of::<Capture>();
    let demand = RetirementDemand { copy_bytes: frame + args.len() * 4, capacity_bytes: frame + MAX_ARGUMENT_BYTES * 4, depth: 1, ..Default::default() };
    cx.admit_supply(demand)?;
    if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
        let work = args.len().max(1) as u64;
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(None); }
        let link = action_link(args)?;
        let selected = link.clone();
        let mut progress = receipt(demand);
        progress.retained_capacity_bytes = frame + link_capacity(&selected) + link_capacity(&link);
        if !progress.fits(grant) || effect.actual().is_some() { return Err(invalid("portable weather decoder birth exceeds its allocation quote")); }
        let layout = std::alloc::Layout::new::<Capture>();
        *effect.actual() = Some(0);
        let pointer = std::ptr::NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<Capture>()).ok_or_else(|| invalid("portable weather decoder allocation refused"))?;
        *effect.actual() = Some(progress.retained_capacity_bytes);
        let capture = Capture {
            source: source.take(), reader: None, link: ControlledRetirement::retain((selected, link)), text: ControlledRetirement::retain(Text::default()),
            rows: ControlledRetirement::empty(), stage: Stage::default(), validation: Default::default(), append: PagedUtf8AppendCursor::default(), progress: Default::default(), extent, phase: Phase::Read,
        };
        let owned = unsafe { pointer.as_ptr().write(capture); Box::from_raw(pointer.as_ptr()) };
        *receiving = Some(NaturalFileDecodeOwner::Controlled(owned));
        Ok(Some(progress))
    })? else { return Ok(false); };
    cx.consume_work(performed);
    let Some(progress) = result? else { return Ok(false); };
    cx.consume_retained(progress)?;
    Ok(true)
}

fn apply<T>(cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64, change: impl FnOnce() -> Result<T, ValueError>) -> Result<Option<T>, OriginalTurnFailure> {
    cx.admit_supply(demand)?;
    let grant = cx.retained_grant();
    let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(None); }
        change().map(Some)
    })? else { return Ok(None); };
    cx.consume_work(performed);
    let result = result?;
    if result.is_some() { cx.consume_retained(receipt(demand))?; }
    Ok(result)
}

fn close_controlled(owner: &mut dyn ErasedSnapshotRetirement, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let demand = owner.next_demand(grant.maximum_copy_bytes)?;
    if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(Default::default()); }
    let birth = owner.requires_original_birth();
    let Some((poll, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
        cx.with_native_retirement(|native| native.with_original_close(|loan| {
            Ok(if birth { owner.close_original_birth_step(loan, grant) }
                else { owner.close_original_step(loan, grant.maximum_copy_bytes, effect) })
        }))
    })? else { return Ok(Default::default()); };
    let turn = match poll {
        Ok(RetainedWorkPoll::Complete(turn)) => turn,
        Ok(RetainedWorkPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
        Err(error) => { cx.consume_work(performed); return Err(error.into()); }
    };
    Ok(semio_framework_job::receive_original_retained_work(cx, turn)?.progress())
}

fn needs_control(owner: &dyn ErasedSnapshotRetirement) -> bool { owner.requires_original_birth() || owner.requires_original_control() }

impl Capture {
    fn advance_inner(&mut self, cx: &mut StepContext<'_>, invalid_file: &mut Option<ValueError>) -> Result<Option<Mutations>, OriginalTurnFailure> {
        match self.phase {
            Phase::Read => {
                if self.reader.is_none() {
                    if NaturalFilePagedRead::admit(&mut self.source, &mut self.reader, cx)? { self.progress.completed_work_units += 1; }
                } else {
                    let reader = self.reader.as_mut().unwrap();
                    for _ in 0..16 {
                        let Some(count) = reader.advance(self.stage.fill(), cx)? else { break; };
                        self.stage.record(count)?;
                        self.progress.consumed_input_bytes += count;
                        self.progress.completed_work_units += 1;
                        if self.stage.fill().is_empty() || reader.position() == self.extent {
                            self.phase = Phase::Validate;
                            break;
                        }
                    }
                }
            }
            Phase::Validate => {
                let eof = self.progress.consumed_input_bytes == self.extent;
                let work = (APPEND_BODY - self.stage.fill().len()).max(1) as u64;
                if apply(cx, copy(2 * size_of::<usize>() + size_of::<Phase>()), work, || {
                    match self.stage.prepare(eof) {
                        Ok(()) => self.phase = Phase::CheckWeather,
                        Err(error) => *invalid_file = Some(error),
                    }
                    Ok(())
                })?.is_some() { self.progress.completed_work_units += work; }
            }
            Phase::CheckWeather => {
                let eof = self.progress.consumed_input_bytes == self.extent;
                let work = self.stage.text().len().max(1);
                let demand = copy(crate::session::PortableEpwAdmission::copy_bytes(work) + size_of::<Phase>());
                if apply(cx, demand, work as u64, || {
                    match self.validation.push(self.stage.text(), eof) {
                        Ok(()) => self.phase = Phase::Append,
                        Err(error) => *invalid_file = Some(error),
                    }
                    Ok(())
                })?.is_some() { self.progress.completed_work_units += work as u64; }
            }
            Phase::Append => {
                if self.append.complete {
                    if apply(cx, copy(size_of::<Phase>() + size_of::<bool>()), 1, || {
                        self.append.begin_close();
                        self.phase = Phase::CloseAppend;
                        Ok(())
                    })?.is_some() { self.progress.completed_work_units += 1; }
                } else {
                    let text = self.text.original_mut().ok_or_else(|| invalid("portable weather text is retiring"))?;
                    let stage = self.stage.text();
                    let demand = self.append.next_advance_demand(stage, text, APPEND_BODY)?;
                    cx.admit_supply(demand)?;
                    let grant = cx.retained_grant();
                    if !cx.retained_work_can_enter(demand) { return Ok(None); }
                    if let Some((turn, performed)) = cx.with_original_effect(grant, |_, effect| self.append.advance_funded(stage, text, APPEND_BODY, effect))? {
                        cx.consume_work(performed);
                        cx.consume_retained(turn.result?.progress())?;
                        self.progress.completed_work_units += performed as u64;
                        self.progress.owned_output_bytes = text.len();
                    }
                }
            }
            Phase::CloseAppend if !self.append.terminal_is_empty() => {
                let progress = if needs_control(&self.append) { close_controlled(&mut self.append, cx)? } else {
                    let demand = self.append.next_demand(APPEND_BODY)?;
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| self.append.close_step(APPEND_BODY, effect))?.progress()
                };
                if progress != Default::default() { self.progress.completed_work_units += 1; }
            }
            Phase::CloseAppend => {
                let eof = self.progress.consumed_input_bytes == self.extent;
                if apply(cx, copy(size_of::<PagedUtf8AppendCursor>() + 3 + 2 * size_of::<usize>() + size_of::<Phase>()), 1, || {
                    self.append = PagedUtf8AppendCursor::default();
                    self.stage.finish_append();
                    self.phase = if eof { Phase::AllocateRows } else { Phase::Read };
                    Ok(())
                })?.is_some() { self.progress.completed_work_units += 1; }
            }
            Phase::AllocateRows => {
                let bytes = semio_framework_value::retained_clone::allocation::backing::exact_vector_bytes::<EnergyModelMutation>(1)?;
                let demand = RetirementDemand { capacity_bytes: bytes, ..copy(size_of::<ControlledRetirement<Mutations>>()) };
                let grant = cx.retained_grant();
                if let Some((result, work)) = cx.with_original_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                    if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
                    if effect.actual().is_some() { return Err(invalid("portable weather rows already have an allocation recipient")); }
                    *effect.actual() = Some(0);
                    let rows = semio_framework_value::retained_clone::allocation::backing::allocate_exact_vector::<EnergyModelMutation>(1)?;
                    let mut progress = receipt(demand);
                    progress.retained_capacity_bytes = rows.capacity() * size_of::<EnergyModelMutation>();
                    *effect.actual() = Some(progress.retained_capacity_bytes);
                    self.rows = ControlledRetirement::retain(rows);
                    self.phase = Phase::PrepareRow;
                    Ok(Some(progress))
                })? {
                    cx.consume_work(work);
                    if let Some(progress) = result? { cx.consume_retained(progress)?; self.progress.completed_work_units += 1; }
                }
            }
            Phase::PrepareRow => {
                if self.link.original().is_none() || self.text.original().is_none() { return Err(invalid("portable weather publication lost its original owners").into()); }
                let demand = copy(size_of::<SetPortableWeather>() + size_of::<EnergyModelMutation>() + size_of::<Phase>());
                if apply(cx, demand, 1, || {
                    let rows = self.rows.original_mut().filter(|rows| rows.is_empty() && rows.capacity() >= 1).ok_or_else(|| invalid("portable weather edit row is unavailable"))?;
                    let (selected, link) = self.link.take_original().ok_or_else(|| invalid("portable weather pin is absent"))?;
                    let source = self.text.take_original().ok_or_else(|| invalid("portable weather source is absent"))?;
                    rows.push(SetPortableWeather { weather_link: Some(selected), portable_weather: Some(PortableWeather { link, source }) }.into());
                    self.phase = Phase::Publish;
                    Ok(())
                })?.is_some() { self.progress.completed_work_units += 1; }
            }
            Phase::Publish => {
                let result = apply(cx, copy(size_of::<Option<Mutations>>() + size_of::<Phase>()), 1, || {
                    let rows = self.rows.take_original().ok_or_else(|| invalid("portable weather edit is absent"))?;
                    self.phase = Phase::Done;
                    Ok(rows)
                })?;
                if result.is_some() {
                    self.progress.completed_work_units += 1;
                    self.progress.decoded_items = 1;
                }
                return Ok(result);
            }
            Phase::Done | Phase::Closing => return Err(invalid("portable weather capture is closed").into()),
        }
        Ok(None)
    }

    fn retiring(&mut self) -> Option<&mut dyn ErasedSnapshotRetirement> {
        if !self.append.terminal_is_empty() { return Some(&mut self.append); }
        if !self.text.terminal_is_empty() { return Some(&mut self.text); }
        if !self.link.terminal_is_empty() { return Some(&mut self.link); }
        if !self.rows.terminal_is_empty() { return Some(&mut self.rows); }
        self.source.as_mut().filter(|source| !source.terminal_is_empty()).map(|source| source as &mut dyn ErasedSnapshotRetirement)
    }

    fn retirement_owner(&self) -> Option<&dyn ErasedSnapshotRetirement> {
        if !self.append.terminal_is_empty() { return Some(&self.append); }
        if !self.text.terminal_is_empty() { return Some(&self.text); }
        if !self.link.terminal_is_empty() { return Some(&self.link); }
        if !self.rows.terminal_is_empty() { return Some(&self.rows); }
        self.source.as_ref().filter(|source| !source.terminal_is_empty()).map(|source| source as &dyn ErasedSnapshotRetirement)
    }
}

impl NaturalFileDecodeCursor<Mutations> for Capture {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<Mutations>, NaturalFileDecodeFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(NaturalFileDecodeStep::Yield); }
        let before = self.progress;
        let mut invalid_file = None;
        let mutations = self.advance_inner(cx, &mut invalid_file)?;
        if let Some(error) = invalid_file {
            return Err(semio_framework::MediaError::Payload(ACTION.into(), error.message.to_string()).into());
        }
        Ok(match mutations {
            Some(snapshot) => NaturalFileDecodeStep::Complete { snapshot, progress: self.progress },
            None if before != self.progress => NaturalFileDecodeStep::Progress(self.progress),
            None => NaturalFileDecodeStep::Yield,
        })
    }

    fn begin_close(&mut self) { self.phase = Phase::Closing; }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.append.close_started() { return Ok(copy(size_of::<bool>())); }
        if !self.append.terminal_is_empty() { return self.append.next_demand(body); }
        if !self.text.terminal_is_empty() { return self.text.next_demand(body); }
        if !self.link.terminal_is_empty() { return self.link.next_demand(body); }
        if !self.rows.terminal_is_empty() { return self.rows.next_demand(body); }
        self.source.as_ref().map_or(Ok(Default::default()), |source| source.next_demand(body))
    }

    fn original_close_demand(&self) -> Option<RetirementDemand> {
        if self.reader.is_some() { return Some(copy(2 * size_of::<Option<NaturalFilePagedSource>>())); }
        self.retirement_owner().filter(|owner| needs_control(*owner)).and_then(|owner| owner.next_demand(0).ok())
    }

    fn close_original_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        if self.reader.as_mut().is_some_and(|_| self.source.is_some()) { return Err(invalid("portable weather source was returned twice").into()); }
        if let Some(reader) = self.reader.as_mut() {
            if reader.return_source(&mut self.source, cx)? { self.reader = None; }
        } else if let Some(owner) = self.retiring() {
            return Ok(InteractiveJobCloseStep::Pending { progress: close_controlled(owner, cx)? });
        }
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress {
            copied_items: after.copied_items - before.copied_items,
            copied_bytes: after.copied_bytes - before.copied_bytes,
            retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
            released_bytes: after.released_bytes - before.released_bytes,
        };
        Ok(InteractiveJobCloseStep::Pending { progress })
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        if !self.append.close_started() {
            let demand = copy(size_of::<bool>());
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(PluginLifecycleStep::Progress(Default::default())); }
            self.append.begin_close();
            return Ok(PluginLifecycleStep::Progress(receipt(demand)));
        }
        let body = effect.grant().maximum_copy_bytes;
        let Some(owner) = self.retiring() else { return Ok(PluginLifecycleStep::Complete(Default::default())); };
        let step = store::os_store::snapshot_read::settle_close_poll(owner.close_step(body, effect))?;
        Ok(PluginLifecycleStep::Progress(step.progress()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.phase == Phase::Closing && self.reader.is_none() && self.append.terminal_is_empty()
            && self.text.terminal_is_empty() && self.link.terminal_is_empty() && self.rows.terminal_is_empty()
            && self.source.as_ref().is_none_or(|source| source.terminal_is_empty())
    }
}
