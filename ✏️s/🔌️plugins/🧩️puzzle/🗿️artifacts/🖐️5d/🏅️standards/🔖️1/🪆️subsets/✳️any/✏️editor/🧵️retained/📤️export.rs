//! 📤️ Reads geometry from the mounted revision before publishing a Puzzle5D export.
use super::{export_snapshot, puzzle5d_document_from_snapshot, puzzle5d_notice_emit, Puzzle5dCommand, Puzzle5dEditor, Puzzle5dPlaySnapshot};
use super::stl_command::{StlCommandStep, StlExportCommand};
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES;
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_persistent::list::{PagedList, PagedListReservationFailure, PagedListReservationOutcome};
use semio_plugin::{app::{ArtifactOwnedToolJobContext, DocumentCurrentByteReadSession, DOCUMENT_CURRENT_BYTE_PAGE_BYTES}, kernel::{Effect, UiDirtyScope}, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep}, EditorApp, Emit, Fault};

const INPUT_BUDGET: usize = crate::retained_command::PUZZLE_COMMAND_OUTPUT_BYTES;
const READ_PREVIEW: &[u8] = r#"{"en":"Reading selected meshes","de":"Ausgewählte Netze werden gelesen"}"#.as_bytes();
type SourceRows = PagedList<SourceMesh, { crate::retained_command::PUZZLE_COMMAND_WORK_ITEMS }>;

#[derive(semio_framework_value::RetireOwned)]
struct SourceMesh {
    part: usize,
    bytes: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
enum Stage {
    #[default]
    Find,
    Request,
    Read,
    Reserve,
    Admit,
    Take,
    Close,
    Complete,
}

pub struct Puzzle5dExportWork {
    stage: Stage,
    part: usize,
    byte_count: usize,
    read: Option<DocumentCurrentByteReadSession>,
    sources: ControlledRetirement<SourceRows>,
    stl: Option<StlExportCommand>,
    use_contiguous_stl: bool,
}

impl Default for Puzzle5dExportWork {
    fn default() -> Self {
        Self { stage: Stage::Find, part: 0, byte_count: 0, read: None, sources: ControlledRetirement::retain(SourceRows::new()), stl: None, use_contiguous_stl: false }
    }
}

fn release_read_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<DocumentCurrentByteReadSession>>() + size_of::<usize>() + size_of::<Stage>(), depth: 1, ..Default::default() }
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn source_extent(total: usize, length: usize) -> Option<usize> {
    let maximum = DOCUMENT_CURRENT_BYTE_PAGE_BYTES.min(GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES);
    (1..=maximum).contains(&length).then(|| total.checked_add(length)).flatten()
        .filter(|sum| *sum <= INPUT_BUDGET)
}

fn is_stl(command: &Puzzle5dCommand) -> bool {
    command.args().and_then(|args| args.get("format")).and_then(semio_framework_pack_json::Value::as_str) == Some("stl")
}

fn streaming_stl_birth_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<StlExportCommand>>(), depth: 1, ..Default::default() }
}

const STL_PREVIEW: &[u8] = r#"{"en":"Preparing streamed STL","de":"STL-Datenstrom wird vorbereitet"}"#.as_bytes();

fn replay<A: Puzzle5dEditor>() -> ArtifactCommandWorkStep<EditorApp<A>> {
    ArtifactCommandWorkStep::Replay { stage: "read-document-meshes", preview: READ_PREVIEW }
}

fn failed<A: Puzzle5dEditor>(message: String) -> ArtifactCommandWorkStep<EditorApp<A>> {
    ArtifactCommandWorkStep::Complete(Emit { effects: vec![Effect::Notify { message }], ui_scope: UiDirtyScope::None, ..Default::default() })
}

fn source_url(snapshot: &Puzzle5dPlaySnapshot, index: usize) -> Option<&str> {
    let typed = snapshot.typed();
    typed.parts.get(index).and_then(|part| typed.part_mesh_url(part)).filter(|url| url.starts_with("semio-blob:"))
}

fn charge(cx: &mut StepContext<'_>, demand: RetirementDemand, allocated: usize, released: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: allocated, released_bytes: released })?;
    cx.consume_fuel(1);
    Ok(())
}

impl Puzzle5dExportWork {
    fn source(&self, snapshot: &Puzzle5dPlaySnapshot, url: &str) -> Option<&[u8]> {
        self.sources.original()?.iter().find(|row| source_url(snapshot, row.part) == Some(url)).map(|row| row.bytes.as_slice())
    }

    fn reserve_demand(&self) -> Result<RetirementDemand, ValueError> {
        let rows = self.sources.original().ok_or_else(|| invalid("puzzle5d-export-mesh-directory-retired"))?;
        if rows.has_reserved_slot() { return Ok(RetirementDemand { copy_bytes: size_of::<Stage>(), depth: 1, ..Default::default() }); }
        Ok(RetirementDemand {
            copy_bytes: rows.next_reserve_copy_byte_demand()?,
            capacity_bytes: rows.next_allocation_bytes()?,
            depth: rows.next_reserve_depth_demand()?,
            ..Default::default()
        })
    }

    fn reserve_slot(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = self.reserve_demand()?;
        let rows = self.sources.original_mut().ok_or_else(|| invalid("puzzle5d-export-mesh-directory-retired"))?;
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        if rows.has_reserved_slot() {
            charge(cx, demand, 0, 0)?;
            return Ok(true);
        }
        if let Some((turn, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| rows.reserve_one_funded(effect))? {
            cx.consume_work(work);
            match turn.result {
                Ok(PagedListReservationOutcome::Denied) => {}
                Ok(PagedListReservationOutcome::Ready(progress)) => cx.consume_retained(progress)?,
                Err(PagedListReservationFailure::Work(error)) => return Err(OriginalTurnFailure::debit_original(error, cx)),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                    let progress = RetainedCloneProgress {
                        copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0),
                        copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default()
                    };
                    return Err(OriginalTurnFailure::debit_original(ValueError::from(error.refusal()).with_retained_progress(progress), cx));
                }
            }
        }
        Ok(false)
    }

    fn admit_demand(&self) -> Result<RetirementDemand, ValueError> {
        let mut demand = self.sources.original().ok_or_else(|| invalid("puzzle5d-export-mesh-directory-retired"))?.push_reserved_source_demand()?;
        demand.copy_bytes += size_of::<Stage>();
        Ok(demand)
    }

    fn admit_slot(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = self.admit_demand()?;
        if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let rows = self.sources.original_mut().ok_or_else(|| invalid("puzzle5d-export-mesh-directory-retired"))?;
        let mut slot = Some(SourceMesh { part: self.part, bytes: Vec::new() });
        let mut grant = cx.retained_grant();
        grant.maximum_copy_bytes -= size_of::<Stage>();
        let turn = rows.push_reserved_source_step(&mut slot, cx.fuel_remaining(), grant);
        cx.consume_work(turn.work);
        let mut progress = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?.progress();
        if slot.is_none() { progress.copied_bytes += size_of::<Stage>(); }
        cx.consume_retained(progress)?;
        Ok(slot.is_none())
    }

    fn close_read(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(read) = self.read.as_mut() else { return Ok(true); };
        if !read.terminal_is_empty() {
            read.close(cx)?;
            return Ok(false);
        }
        let demand = release_read_demand();
        if cx.retirement_should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        charge(cx, demand, 0, 0)?;
        self.read = None;
        Ok(true)
    }

    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(stl) = self.stl.as_ref().filter(|stl| !stl.terminal_is_empty()) { return stl.close_demand(body); }
        if let Some(read) = &self.read {
            return if read.terminal_is_empty() { Ok(release_read_demand()) } else { read.close_demand(body) };
        }
        if self.sources.terminal_is_empty() { return Ok(RetirementDemand::default()); }
        self.sources.next_demand(body)
    }

    fn empty(&self) -> bool {
        self.read.is_none() && self.sources.terminal_is_empty() && self.stl.as_ref().is_none_or(StlExportCommand::terminal_is_empty)
    }

    fn publish<A: Puzzle5dEditor>(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, format: &str) -> Result<ArtifactCommandWorkStep<EditorApp<A>>, OriginalTurnFailure> {
        let view = input.context.and_then(|context| context.view_state.as_deref());
        let locale = view.map(|view| view.locale.as_str()).unwrap_or_default();
        let publication = if export_snapshot::puzzle5d_export_is_assembly(format) {
            export_snapshot::puzzle5d_export_paged_source_publication(input.snapshot.typed(), format, locale, |url| self.source(input.snapshot, url))?
        } else {
            let document = puzzle5d_document_from_snapshot(input.snapshot.typed()).map_err(|_| Fault::from("puzzle5d-export-document-malformed"))?;
            export_snapshot::puzzle5d_export_publication(&document, format, locale)?
        };
        self.stage = Stage::Complete;
        Ok(match publication {
            export_snapshot::Puzzle5dExportPublication::Inline(effects) => ArtifactCommandWorkStep::Complete(Emit { effects, ui_scope: UiDirtyScope::None, ..Default::default() }),
            export_snapshot::Puzzle5dExportPublication::Segmented(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
            export_snapshot::Puzzle5dExportPublication::Refused(_) => ArtifactCommandWorkStep::Complete(puzzle5d_notice_emit(view, |labels| labels.export_too_large.as_str())),
            export_snapshot::Puzzle5dExportPublication::Failed(message) => failed::<A>(message),
        })
    }

    fn find<A: Puzzle5dEditor>(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, format: &str, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<A>>, OriginalTurnFailure> {
        if self.part == input.snapshot.typed().parts.len() || !export_snapshot::puzzle5d_export_is_assembly(format) {
            return self.publish(input, format);
        }
        let Some(url) = source_url(input.snapshot, self.part).filter(|url| self.source(input.snapshot, url).is_none()) else {
            let demand = RetirementDemand { copy_bytes: size_of::<usize>(), depth: 1, ..Default::default() };
            if !cx.should_yield() && cx.retained_grant().maximum_items > 0 && cx.retained_work_can_enter(demand) {
                charge(cx, demand, 0, 0)?;
                let count = input.snapshot.typed().parts.len();
                let end = (self.part + 32).min(count);
                self.part += 1;
                while self.part < end && !cx.should_yield()
                    && source_url(input.snapshot, self.part).is_none_or(|url| self.source(input.snapshot, url).is_some())
                {
                    cx.consume_fuel(1);
                    self.part += 1;
                }
            }
            return Ok(replay::<A>());
        };
        let Some(authority) = input.context.and_then(|context| context.document_original_read(input.operation)) else {
            self.stage = Stage::Complete;
            let view = input.context.and_then(|context| context.view_state.as_deref());
            return Ok(ArtifactCommandWorkStep::Complete(puzzle5d_notice_emit(view, |labels| labels.export_mesh_unavailable.as_str())));
        };
        if let Some(read) = DocumentCurrentByteReadSession::begin(authority, url, cx)? {
            let total = source_extent(self.byte_count, read.length());
            self.read = Some(read);
            if let Some(total) = total {
                self.byte_count = total;
                self.stage = Stage::Request;
            } else {
                self.stage = Stage::Complete;
                let view = input.context.and_then(|context| context.view_state.as_deref());
                return Ok(ArtifactCommandWorkStep::Complete(puzzle5d_notice_emit(view, |labels| labels.export_too_large.as_str())));
            }
        }
        Ok(replay::<A>())
    }
}

impl<A: Puzzle5dEditor> ArtifactCommandWork<EditorApp<A>> for Puzzle5dExportWork {
    fn tool_id(&self) -> &'static str { "exportSnapshot" }

    fn extent(&self, command: &Puzzle5dCommand, snapshot: &Puzzle5dPlaySnapshot, _interaction: &protocol::InteractionState, _context: Option<&ArtifactOwnedToolJobContext<EditorApp<A>>>) -> Option<usize> {
        let assembly = command.args().and_then(|args| args.get("format")).and_then(semio_framework_pack_json::Value::as_str)
            .is_some_and(export_snapshot::puzzle5d_export_is_assembly);
        Some(if assembly { snapshot.typed().parts.len().max(1) } else { 1 })
    }

    fn work_demands(&self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, body: usize) -> Result<RetirementDemand, ValueError> {
        if is_stl(input.command) && !self.use_contiguous_stl {
            return match &self.stl {
                Some(work) => work.demand(input.snapshot, body),
                None => Ok(streaming_stl_birth_demand()),
            };
        }
        match self.stage {
            Stage::Find if source_url(input.snapshot, self.part).is_some_and(|url| self.source(input.snapshot, url).is_none()) => Ok(DocumentCurrentByteReadSession::begin_demand()),
            Stage::Request => Ok(DocumentCurrentByteReadSession::request_demand()),
            Stage::Read => self.read.as_ref().ok_or_else(|| invalid("puzzle5d-export-read-missing"))?.demand(body),
            Stage::Reserve => self.reserve_demand(),
            Stage::Admit => self.admit_demand(),
            Stage::Take => Ok(DocumentCurrentByteReadSession::transfer_page_demand()),
            Stage::Close => self.close_demand(body),
            _ => crate::retained_command::step_demands::<EditorApp<A>>(size_of::<Self>()),
        }
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<A>>, OriginalTurnFailure> {
        if is_stl(input.command) && !self.use_contiguous_stl {
            let Some(work) = self.stl.as_mut() else {
                let demand = streaming_stl_birth_demand();
                if !cx.should_yield() && !cx.is_cancelled() && cx.retained_grant().maximum_items != 0 && cx.retained_work_can_enter(demand) {
                    charge(cx, demand, 0, 0)?;
                    self.stl = Some(StlExportCommand::new());
                }
                return Ok(ArtifactCommandWorkStep::Replay { stage: "stream-assembly-stl", preview: STL_PREVIEW });
            };
            let step = work.advance(input, cx)?;
            let preview = work.preview();
            return Ok(match step {
                StlCommandStep::Replay => ArtifactCommandWorkStep::Replay { stage: "stream-assembly-stl", preview },
                StlCommandStep::Progress => ArtifactCommandWorkStep::Progress { stage: "stream-assembly-stl", preview },
                StlCommandStep::Parked => ArtifactCommandWorkStep::Pending { stage: "stream-assembly-stl", preview },
                StlCommandStep::Complete(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                StlCommandStep::FallBack => {
                    if !work.terminal_is_empty() { return Err(invalid("stl-fallback-still-owns-source").into()); }
                    self.use_contiguous_stl = true;
                    replay::<A>()
                }
            });
        }
        match self.stage {
            Stage::Find => {
                let format = input.command.args().and_then(|args| args.get("format")).and_then(semio_framework_pack_json::Value::as_str).unwrap_or("json");
                return self.find(input, format, cx);
            }
            Stage::Request => {
                let read = self.read.as_mut().ok_or_else(|| invalid("puzzle5d-export-read-missing"))?;
                if read.request_page(0, read.length(), cx)? { self.stage = Stage::Read; }
            }
            Stage::Read => {
                let read = self.read.as_mut().ok_or_else(|| invalid("puzzle5d-export-read-missing"))?;
                read.advance(cx)?;
                if read.refused() {
                    self.stage = Stage::Complete;
                    let view = input.context.and_then(|context| context.view_state.as_deref());
                    return Ok(ArtifactCommandWorkStep::Complete(puzzle5d_notice_emit(view, |labels| labels.export_mesh_unavailable.as_str())));
                }
                if read.page().is_some() { self.stage = Stage::Reserve; }
                else if read.waiting() { return Ok(ArtifactCommandWorkStep::Pending { stage: "read-document-meshes", preview: READ_PREVIEW }); }
            }
            Stage::Reserve => {
                if self.reserve_slot(cx)? { self.stage = Stage::Admit; }
            }
            Stage::Admit => {
                if self.admit_slot(cx)? { self.stage = Stage::Take; }
            }
            Stage::Take => {
                let read = self.read.as_mut().ok_or_else(|| invalid("puzzle5d-export-read-missing"))?;
                let rows = self.sources.original_mut().ok_or_else(|| invalid("puzzle5d-export-mesh-directory-retired"))?;
                let row = rows.len().checked_sub(1).and_then(|index| rows.get_mut(index)).ok_or_else(|| invalid("puzzle5d-export-source-slot-missing"))?;
                if let Some(bytes) = read.transfer_page(cx)? {
                    row.bytes = bytes;
                    self.stage = Stage::Close;
                }
            }
            Stage::Close => {
                if self.close_read(cx)? {
                    self.part += 1;
                    self.stage = Stage::Find;
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "read-document-meshes", preview: READ_PREVIEW });
                }
            }
            Stage::Complete => return Err(Fault::from("puzzle5d-export-work-repeated").into()),
        }
        Ok(replay::<A>())
    }

    fn publishes_checkpoints(&self) -> bool { false }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        if let Some(stl) = self.stl.as_mut().filter(|stl| !stl.terminal_is_empty()) {
            stl.close_step(cx)?;
        } else if self.read.is_some() {
            self.close_read(cx)?;
        } else if !self.sources.terminal_is_empty() {
            let sources = &mut self.sources;
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = sources.next_demand(body)?;
            if !cx.retirement_should_yield() && cx.retained_work_can_enter(demand) {
                close_original_effect_step(cx, demand, |effect| sources.step(body, effect))?;
            }
        }
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress {
            copied_items: after.copied_items - before.copied_items,
            copied_bytes: after.copied_bytes - before.copied_bytes,
            retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
            released_bytes: after.released_bytes - before.released_bytes,
        };
        Ok(if self.empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demand(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.empty() }
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn retained_export_source_extents_follow_the_command_budget() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🔣️source-extents.json")).unwrap();
        assert_eq!(cases["aggregate"].as_u64(), Some(INPUT_BUDGET as u64));
        assert_eq!(cases["page"].as_u64(), Some(DOCUMENT_CURRENT_BYTE_PAGE_BYTES.min(GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES) as u64));
        for row in cases["cases"].as_array().unwrap() {
            let total = row["total"].as_u64().unwrap() as usize;
            let length = row["length"].as_u64().unwrap() as usize;
            assert_eq!(source_extent(total, length), row["acceptedTotal"].as_u64().map(|value| value as usize));
        }
    }
}
