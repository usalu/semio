//! 📤️ The two-pass STL job for mounted retained GLB assemblies.
use super::{Puzzle5dEditor, Puzzle5dPlaySnapshot};
use crate::editor::puzzle5d::terminology::puzzle5d_labels;
use super::stl_assembly::{piece::{StlPieceBuild, StlPose}, AssemblyStep, StlAssemblyDriver};
use super::stl_geometry::StlGeometryPreparation;
use super::stl_source::HeaderProgress;
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::{app::{ArtifactDownloadOutput, ArtifactOutputChunks, DocumentCurrentByteReadSession}, retained_command::ArtifactCommandInputs, EditorApp};
use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::schema::document_records::Puzzle5dScale;
use semio_s_plugin_puzzle_assembly::glb_triangles::scene::StlAssemblyCount;

const LIMIT: usize = ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Check, Count, StartWriter, Write, EndInput, Name, Deliver, FallingBack, Complete }

pub(super) enum StlCommandStep { Replay, Progress, Parked, FallBack, Complete(ArtifactDownloadOutput) }

#[derive(semio_framework_value::RetireOwned)]
struct DownloadLabels { filename: String, mime: String, notices: Vec<String> }

pub(super) struct StlExportCommand {
    phase: Phase,
    part: usize,
    count: StlAssemblyCount,
    building: Option<StlPieceBuild>,
    offering: bool,
    writer: Option<StlAssemblyDriver>,
    labels: Option<DownloadLabels>,
    retiring_labels: Option<ControlledRetirement<DownloadLabels>>,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn fixed<T>() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<T>(), depth: 1, ..Default::default() } }

fn admits(cx: &StepContext<'_>, demand: RetirementDemand) -> bool {
    cx.retained_grant().maximum_items != 0 && cx.retained_work_can_enter(demand)
}

fn paid(cx: &mut StepContext<'_>, demand: RetirementDemand, capacity: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

fn source(snapshot: &Puzzle5dPlaySnapshot, index: usize) -> Option<&str> {
    let snapshot = snapshot.typed();
    let part = snapshot.parts.get(index)?;
    snapshot.part_mesh_url(part).filter(|url| DocumentCurrentByteReadSession::declared_length(url).is_some())
}

fn pose(snapshot: &Puzzle5dPlaySnapshot, index: usize) -> Result<StlPose, ValueError> {
    let part = snapshot.typed().parts.get(index).ok_or_else(|| invalid("stl-export-piece-missing"))?;
    let mesh = &part.part_3d;
    let scale = match &mesh.scale {
        Some(Puzzle5dScale::Uniform(scale)) => [*scale; 3],
        Some(Puzzle5dScale::Vec3(scale)) => *scale,
        None => [1.0; 3],
    };
    Ok(StlPose { translation: mesh.origin, rotation: mesh.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), scale })
}

fn label_demand(label: Option<&str>) -> RetirementDemand {
    let capacity_bytes = label.map_or(0, str::len).min(200) + 384;
    RetirementDemand { copy_bytes: size_of::<DownloadLabels>() + capacity_bytes, capacity_bytes, depth: 1, ..Default::default() }
}

impl StlExportCommand {
    /// 🗺️ Publishes the current pass in the command progress surface.
    pub fn preview(&self) -> &'static [u8] {
        match self.phase {
            Phase::Check => r#"{"en":"Checking STL sources","de":"STL-Quellen werden geprüft"}"#.as_bytes(),
            Phase::Count | Phase::StartWriter => r#"{"en":"Counting STL triangles","de":"STL-Dreiecke werden gezählt"}"#.as_bytes(),
            Phase::Write => r#"{"en":"Writing STL geometry","de":"STL-Geometrie wird geschrieben"}"#.as_bytes(),
            Phase::EndInput | Phase::Name | Phase::Deliver | Phase::Complete => r#"{"en":"Finalizing STL download","de":"STL-Download wird vorbereitet"}"#.as_bytes(),
            Phase::FallingBack => r#"{"en":"Preparing assembly meshes","de":"Baugruppennetze werden vorbereitet"}"#.as_bytes(),
        }
    }

    pub fn new() -> Self {
        Self { phase: Phase::Check, part: 0, count: StlAssemblyCount::default(), building: None, offering: false, writer: None, labels: None, retiring_labels: None }
    }

    pub fn demand(&self, snapshot: &Puzzle5dPlaySnapshot, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.phase {
            Phase::Check => Ok(fixed::<(usize, Phase)>()),
            Phase::Count => {
                match self.building.as_ref() {
                    Some(building) if building.counted().is_some() => {
                        if building.terminal_is_empty() { Ok(fixed::<(Option<StlPieceBuild>, StlAssemblyCount, usize)>()) }
                        else { building.close_demand(body) }
                    }
                    Some(building) => building.demand(body),
                    None => StlGeometryPreparation::begin_demand(),
                }
            }
            Phase::StartWriter => Ok(StlAssemblyDriver::begin_demand()),
            Phase::Write => {
                let writer = self.writer.as_ref().ok_or_else(|| invalid("stl-export-writer-missing"))?;
                if let Some(building) = &self.building {
                    if self.offering {
                        return if building.terminal_is_empty() { Ok(fixed::<Option<StlPieceBuild>>()) } else { building.close_demand(body) };
                    }
                    if building.offered() { return Ok(StlAssemblyDriver::piece_demand()); }
                    return building.demand(body);
                }
                if writer.needs_piece()? {
                    return if self.part < snapshot.typed().parts.len() {
                        StlGeometryPreparation::begin_demand()
                    } else { Ok(StlAssemblyDriver::finish_input_demand()) };
                }
                writer.demand(body)
            }
            Phase::EndInput => self.writer.as_ref().ok_or_else(|| invalid("stl-export-writer-missing"))?.demand(body),
            Phase::Name => Ok(label_demand(snapshot.typed().label.as_deref())),
            Phase::Deliver => Ok(super::stl_output_sink::StlOutputSink::take_demand()),
            Phase::FallingBack => self.close_demand(body),
            Phase::Complete => Ok(RetirementDemand::default()),
        }
    }

    fn begin_piece<A: Puzzle5dEditor>(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, write: bool, cx: &mut StepContext<'_>) -> Result<StlCommandStep, OriginalTurnFailure> {
        let authority = input.context.and_then(|context| context.document_original_read(input.operation))
            .ok_or_else(|| invalid("stl-export-document-authority-missing"))?;
        let url = source(input.snapshot, self.part).ok_or_else(|| invalid("stl-export-piece-source-missing"))?;
        if let Some(building) = StlPieceBuild::begin(authority, url, pose(input.snapshot, self.part)?, write, cx)? {
            self.building = Some(building);
        }
        Ok(StlCommandStep::Replay)
    }

    fn count_step<A: Puzzle5dEditor>(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<StlCommandStep, OriginalTurnFailure> {
        let Some(building) = self.building.as_mut() else { return self.begin_piece(input, false, cx); };
        if let Some(summary) = building.counted() {
            if !building.terminal_is_empty() {
                building.close_step(cx)?;
                return Ok(StlCommandStep::Replay);
            }
            let demand = fixed::<(Option<StlPieceBuild>, StlAssemblyCount, usize)>();
            if cx.should_yield() || !admits(cx, demand) { return Ok(StlCommandStep::Replay); }
            paid(cx, demand, 0)?;
            self.count.add(summary).map_err(invalid)?;
            self.building = None;
            self.part += 1;
            if self.part == input.snapshot.typed().parts.len() {
                self.part = 0;
                self.phase = Phase::StartWriter;
            }
            return Ok(StlCommandStep::Progress);
        }
        Ok(match building.advance(cx)? {
            HeaderProgress::Parked => StlCommandStep::Parked,
            HeaderProgress::Unsupported => {
                self.phase = Phase::FallingBack;
                StlCommandStep::Replay
            }
            _ => StlCommandStep::Replay,
        })
    }

    fn write_step<A: Puzzle5dEditor>(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<StlCommandStep, OriginalTurnFailure> {
        let writer = self.writer.as_mut().ok_or_else(|| invalid("stl-export-writer-missing"))?;
        if let Some(building) = self.building.as_mut() {
            if self.offering {
                if !building.terminal_is_empty() {
                    building.close_step(cx)?;
                } else {
                    let demand = fixed::<Option<StlPieceBuild>>();
                    if !cx.retirement_should_yield() && admits(cx, demand) {
                        paid(cx, demand, 0)?;
                        self.building = None;
                    }
                }
                return Ok(StlCommandStep::Replay);
            }
            if building.offered() {
                self.offering = writer.admit_piece(building.piece_slot(), cx)?;
                return Ok(StlCommandStep::Replay);
            }
            return Ok(match building.advance(cx)? {
                HeaderProgress::Unsupported => return Err(invalid("stl-piece-format-changed").into()),
                HeaderProgress::Parked => StlCommandStep::Parked,
                _ => StlCommandStep::Replay,
            });
        }
        if writer.needs_piece()? {
            if self.part < input.snapshot.typed().parts.len() { return self.begin_piece(input, true, cx); }
            if writer.finish_input(cx)? { self.phase = Phase::EndInput; }
            return Ok(StlCommandStep::Replay);
        }
        Ok(match writer.advance(cx)? {
            AssemblyStep::Parked => StlCommandStep::Parked,
            AssemblyStep::PieceFinished => {
                self.offering = false;
                self.part += 1;
                StlCommandStep::Progress
            }
            AssemblyStep::Progress => StlCommandStep::Replay,
            AssemblyStep::Ready | AssemblyStep::NeedPiece => return Err(invalid("stl-export-write-stage-mismatch").into()),
        })
    }

    pub fn advance<A: Puzzle5dEditor>(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<StlCommandStep, OriginalTurnFailure> {
        match self.phase {
            Phase::Check => {
                let how_many = input.snapshot.typed().parts.len();
                if how_many == 0 { return Ok(StlCommandStep::FallBack); }
                let demand = fixed::<(usize, Phase)>();
                if cx.should_yield() || !admits(cx, demand) { return Ok(StlCommandStep::Replay); }
                paid(cx, demand, 0)?;
                let end = (self.part + 16).min(how_many);
                while self.part < end && !cx.should_yield() {
                    if source(input.snapshot, self.part).is_none() {
                        return Ok(StlCommandStep::FallBack);
                    }
                    self.part += 1;
                    cx.consume_fuel(1);
                }
                if self.part == how_many {
                    self.part = 0;
                    self.phase = Phase::Count;
                }
            }
            Phase::Count => return self.count_step(input, cx),
            Phase::StartWriter => {
                if StlAssemblyDriver::begin_original(self.count.faces, LIMIT, &mut self.writer, cx)? {
                    self.phase = Phase::Write;
                }
            }
            Phase::Write => return self.write_step(input, cx),
            Phase::EndInput => {
                let writer = self.writer.as_mut().ok_or_else(|| invalid("stl-export-writer-missing"))?;
                if writer.advance(cx)? == AssemblyStep::Ready { self.phase = Phase::Name; }
            }
            Phase::Name => {
                let label = input.snapshot.typed().label.as_deref();
                let demand = label_demand(label);
                if cx.should_yield() || !admits(cx, demand) { return Ok(StlCommandStep::Replay); }
                let allocation = |_| ValueError::literal(ValueRefusalKind::AllocationFailed, "stl-output-label-allocation");
                let mut filename = String::new();
                filename.try_reserve_exact(label.map_or(0, str::len).min(200) + 16).map_err(allocation)?;
                for character in label.unwrap_or_default().chars().take(200) {
                    if character.is_ascii_alphanumeric() {
                        filename.push(character.to_ascii_lowercase());
                    } else if !filename.is_empty() && !filename.ends_with('-') {
                        filename.push('-');
                    }
                }
                if filename.ends_with('-') { filename.pop(); }
                if filename.is_empty() { filename.push_str("puzzle-5d"); }
                filename.push_str(".stl");
                let mime = String::from("model/stl");
                let view = input.context.and_then(|context| context.view_state.as_deref());
                let notices = if self.count.has_materials || self.count.non_surface_primitives != 0 {
                    view.and_then(puzzle5d_labels).map(|labels| labels.stl_surface_export_notice.as_str().to_string()).into_iter().collect::<Vec<_>>()
                } else { Vec::new() };
                let bytes = filename.capacity() + mime.capacity() + notices.capacity() * size_of::<String>() + notices.iter().map(String::capacity).sum::<usize>();
                paid(cx, demand, bytes)?;
                self.labels = Some(DownloadLabels { filename, mime, notices });
                self.phase = Phase::Deliver;
            }
            Phase::Deliver => {
                if let Some(chunks) = self.writer.as_mut().ok_or_else(|| invalid("stl-export-writer-missing"))?.take(cx)? {
                    let labels = self.labels.take().ok_or_else(|| invalid("stl-export-labels-missing"))?;
                    let output = ArtifactDownloadOutput::new(labels.filename, labels.mime, None, chunks)?.with_notices(labels.notices)?;
                    self.phase = Phase::Complete;
                    return Ok(StlCommandStep::Complete(output));
                }
            }
            Phase::FallingBack => {
                self.close_step(cx)?;
                if self.terminal_is_empty() { return Ok(StlCommandStep::FallBack); }
            }
            Phase::Complete => return Err(invalid("stl-export-work-repeated").into()),
        }
        Ok(StlCommandStep::Replay)
    }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(building) = self.building.as_ref().filter(|owner| !owner.terminal_is_empty()) { return building.close_demand(body); }
        if let Some(writer) = self.writer.as_ref().filter(|owner| !owner.terminal_is_empty()) { return writer.close_demand(body); }
        if let Some(labels) = self.retiring_labels.as_ref().filter(|owner| !owner.terminal_is_empty()) { return labels.next_demand(body); }
        if self.labels.is_some() { return Ok(fixed::<(Option<DownloadLabels>, Option<ControlledRetirement<DownloadLabels>>)>()); }
        Ok(RetirementDemand::default())
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.building.as_ref().is_none_or(StlPieceBuild::terminal_is_empty) && self.writer.as_ref().is_none_or(StlAssemblyDriver::terminal_is_empty)
            && self.labels.is_none() && self.retiring_labels.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let before = cx.retained_progress();
        if let Some(building) = self.building.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            building.close_step(cx)?;
        } else if let Some(writer) = self.writer.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            writer.close_step(cx)?;
        } else if let Some(labels) = self.retiring_labels.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = labels.next_demand(body)?;
            if !cx.retirement_should_yield() && admits(cx, demand) { close_original_effect_step(cx, demand, |effect| labels.step(body, effect))?; }
        } else if self.labels.is_some() {
            let demand = fixed::<(Option<DownloadLabels>, Option<ControlledRetirement<DownloadLabels>>)>();
            if !cx.retirement_should_yield() && admits(cx, demand) {
                paid(cx, demand, 0)?;
                self.retiring_labels = self.labels.take().map(ControlledRetirement::retain);
            }
        }
        let after = cx.retained_progress();
        let progress = RetainedCloneProgress {
            copied_items: after.copied_items - before.copied_items,
            copied_bytes: after.copied_bytes - before.copied_bytes,
            retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
            released_bytes: after.released_bytes - before.released_bytes,
        };
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } } else { InteractiveJobCloseStep::Pending { progress } })
    }
}
