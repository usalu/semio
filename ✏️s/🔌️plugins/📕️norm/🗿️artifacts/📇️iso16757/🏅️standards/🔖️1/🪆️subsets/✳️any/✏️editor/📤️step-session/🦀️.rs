//! 🧵️ Paid ISO geometry selection, topology, publication and STEP delivery.
use crate::commands::export_step_geometry::{StepBoxSelection, validate_input_authority};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_step_geometry::geometry::StepSessionDelivery;
use semio_s_spatial_kernel_semio_session::{BoxSessionPublication, BoxSessionSource, BoxSessionTopology, SessionCapture, SolidPublication};

type App = semio_plugin::EditorApp<crate::Iso16757PlayApp>;
type Inputs<'a> = semio_plugin::retained_command::ArtifactCommandInputs<'a, App>;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Phase { #[default] Select, AdmitTopology, Topology, TakeTopology, CloseTopology, AdmitPublication, Publication, TakePublication, ClosePublication, AdmitWriter, Writer, TakeText, CloseWriter, Ready }

/// 🧺 Owns the original paid STEP stages until the completed text is handed off.
#[derive(Default)]
pub(crate) struct StepGeometrySession {
    selection: StepBoxSelection,
    topology: Option<BoxSessionTopology>,
    publication: Option<BoxSessionPublication>,
    writer: Option<StepSessionDelivery>,
    capture: Option<SessionCapture>,
    solid: Option<SolidPublication>,
    source: Option<BoxSessionSource>,
    key: Option<String>,
    text: Option<String>,
    phase: Phase,
    closing: bool,
}

fn removal<T>() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>(), depth: 1, ..Default::default() } }
fn remove<T>(slot: &mut Option<T>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let demand = removal::<T>();
    if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(false); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    slot.take();
    Ok(true)
}

impl StepGeometrySession {
    /// 📏️ Quotes the next bounded selection, handoff, writer or close turn.
    pub(crate) fn work_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.phase {
            Phase::Select => Ok(StepBoxSelection::demand()),
            Phase::AdmitTopology => Ok(StepBoxSelection::topology_admission_demand()),
            Phase::Topology | Phase::TakeTopology => self.topology.as_ref().unwrap().next_demand(body),
            Phase::CloseTopology => if self.topology.as_ref().unwrap().terminal_is_empty() { Ok(removal::<BoxSessionTopology>()) } else { self.topology.as_ref().unwrap().close_demand(body) },
            Phase::AdmitPublication => Ok(StepBoxSelection::publication_admission_demand()),
            Phase::Publication | Phase::TakePublication => self.publication.as_ref().unwrap().next_demand(body),
            Phase::ClosePublication => if self.publication.as_ref().unwrap().terminal_is_empty() { Ok(removal::<BoxSessionPublication>()) } else { self.publication.as_ref().unwrap().close_demand(body) },
            Phase::AdmitWriter => Ok(StepBoxSelection::writer_admission_demand()),
            Phase::Writer => self.writer.as_ref().unwrap().next_demand(),
            Phase::TakeText => Ok(RetirementDemand { copy_bytes: std::mem::size_of::<String>(), depth: 1, ..Default::default() }),
            Phase::CloseWriter => if self.writer.as_ref().unwrap().terminal_is_empty() { Ok(removal::<StepSessionDelivery>()) } else { self.writer.as_ref().unwrap().close_demand(body) },
            Phase::Ready => Ok(Default::default()),
        }
    }

    /// ⏭️ Advances one original stage action and returns true only after writer retirement.
    pub(crate) fn step(&mut self, input: &Inputs<'_>, release_limit: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STEP geometry session cancelled").into()); }
        validate_input_authority(input, cx)?;
        if !matches!(input.command, crate::Iso16757Command::ExportStepGeometry(_)) { return Err(ValueError::invariant("STEP geometry command changed").into()); }
        self.selection.xyz(cx)?;
        match self.phase {
            Phase::Select => if self.selection.step(input, cx)? { self.phase = Phase::AdmitTopology; },
            Phase::AdmitTopology => if self.selection.admit_topology(&mut self.topology, cx)? { self.phase = Phase::Topology; },
            Phase::Topology => if self.topology.as_mut().unwrap().step(cx)? { self.phase = Phase::TakeTopology; },
            Phase::TakeTopology => if self.topology.as_mut().unwrap().take(&mut self.capture, &mut self.solid, &mut self.source, cx)? { self.phase = Phase::CloseTopology; },
            Phase::CloseTopology => { let stage = self.topology.as_mut().unwrap(); if stage.terminal_is_empty() { if remove(&mut self.topology, cx)? { self.phase = Phase::AdmitPublication; } } else { stage.close_step(cx)?; } },
            Phase::AdmitPublication => if self.selection.admit_publication(&mut self.capture, &mut self.solid, &mut self.source, &mut self.publication, cx)? { self.phase = Phase::Publication; },
            Phase::Publication => if self.publication.as_mut().unwrap().step(cx)? { self.phase = Phase::TakePublication; },
            Phase::TakePublication => if self.publication.as_mut().unwrap().take(&mut self.capture, &mut self.key, &mut self.source, cx)? { self.phase = Phase::ClosePublication; },
            Phase::ClosePublication => { let stage = self.publication.as_mut().unwrap(); if stage.terminal_is_empty() { if remove(&mut self.publication, cx)? { self.phase = Phase::AdmitWriter; } } else { stage.close_step(cx)?; } },
            Phase::AdmitWriter => if self.selection.admit_writer(&mut self.capture, &mut self.key, &mut self.source, &mut self.writer, release_limit, cx)? { self.phase = Phase::Writer; },
            Phase::Writer => if self.writer.as_mut().unwrap().step(cx)? { self.phase = Phase::TakeText; },
            Phase::TakeText => if self.writer.as_mut().unwrap().take(&mut self.text, cx)? { self.phase = Phase::CloseWriter; },
            Phase::CloseWriter => { let stage = self.writer.as_mut().unwrap(); if stage.terminal_is_empty() { if remove(&mut self.writer, cx)? { self.phase = Phase::Ready; } } else { stage.close_step(cx)?; } },
            Phase::Ready => return Ok(self.text.is_some()),
        }
        Ok(self.phase == Phase::Ready && self.text.is_some())
    }

    /// 📄️ Borrows ready text for the output handoff quote.
    pub(crate) fn text(&self) -> Option<&String> { self.text.as_ref() }
    /// 📤️ Exposes the original text slot for paid output handoff.
    pub(crate) fn text_slot(&mut self) -> &mut Option<String> { &mut self.text }
    /// 🛑 Begins rollback without discarding transferred original owners.
    pub(crate) fn begin_close(&mut self) { self.closing = true; }
    /// 📏️ Quotes the next retained stage or orphan rollback.
    pub(crate) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(stage) = &self.writer { return if stage.terminal_is_empty() { Ok(removal::<StepSessionDelivery>()) } else { stage.close_demand(body) }; }
        if let Some(stage) = &self.publication { return if stage.terminal_is_empty() { Ok(removal::<BoxSessionPublication>()) } else { stage.close_demand(body) }; }
        if let Some(stage) = &self.topology { return if stage.terminal_is_empty() { Ok(removal::<BoxSessionTopology>()) } else { stage.close_demand(body) }; }
        if self.capture.is_some() && self.solid.is_some() { return Ok(StepBoxSelection::publication_admission_demand()); }
        if self.capture.is_some() && self.key.is_some() { return Ok(StepBoxSelection::certified_close_admission_demand()); }
        if let Some(text) = &self.text { return Ok(RetirementDemand { release_bytes: text.capacity(), depth: 1, ..Default::default() }); }
        Ok(Default::default())
    }
    /// 🧹️ Retires one original stage or allocation, including after cancellation.
    pub(crate) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.begin_close();
        self.selection.xyz(cx)?;
        if let Some(stage) = self.writer.as_mut() { if stage.terminal_is_empty() { remove(&mut self.writer, cx)?; } else { stage.close_step(cx)?; } return Ok(false); }
        if let Some(stage) = self.publication.as_mut() { if stage.terminal_is_empty() { remove(&mut self.publication, cx)?; } else { stage.close_step(cx)?; } return Ok(false); }
        if let Some(stage) = self.topology.as_mut() { if stage.terminal_is_empty() { remove(&mut self.topology, cx)?; } else { stage.close_step(cx)?; } return Ok(false); }
        if self.capture.is_some() && self.solid.is_some() { self.selection.admit_unpublished_close(&mut self.capture, &mut self.solid, &mut self.source, &mut self.publication, cx)?; if let Some(stage) = self.publication.as_mut() { stage.begin_close(); } return Ok(false); }
        if self.capture.is_some() && self.key.is_some() { self.selection.admit_certified_close(&mut self.capture, &mut self.key, &mut self.source, &mut self.publication, cx)?; return Ok(false); }
        if let Some(text) = self.text.as_ref() {
            let demand = RetirementDemand { release_bytes: text.capacity(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(false); }
            let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
                let released_bytes = self.text.as_ref().unwrap().capacity();
                drop(self.text.take());
                Ok::<_, ValueError>(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() })
            })? else { return Ok(false); };
            cx.consume_work(work); cx.consume_retained(result?)?; return Ok(false);
        }
        Ok(self.terminal_is_empty())
    }
    /// ✅️ Reports that no original allocation or session remains.
    pub(crate) fn terminal_is_empty(&self) -> bool { self.topology.is_none() && self.publication.is_none() && self.writer.is_none() && self.capture.is_none() && self.solid.is_none() && self.source.is_none() && self.key.is_none() && self.text.is_none() }
}
