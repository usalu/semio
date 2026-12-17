//! 📤️ Export one explicit ISO 16757 geometry object as a bounded standalone IFC4 receipt.
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactToolCompletion, ArtifactView, ConfigView, EditorApp, Emit, Fault, NoConfig, NoConfigMutation, app::ArtifactOutputChunks, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep}};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_2::{GeometryNode, GeometryObject}};
use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
use crate::{Iso16757Command, Iso16757PlayApp, step_output::{DownloadOutputHandoff, DownloadOutputStep, DownloadPublication}};
use std::mem::size_of;

#[path = "📜️serializer.rs"]
mod serializer;
use serializer::{GeometryReceipt, ReceiptPrimitive};

type App = EditorApp<Iso16757PlayApp>;
const PREVIEW: &[u8] = r#"{"en":"Exporting selected geometry","de":"Gewählte Geometrie wird exportiert"}"#.as_bytes();
const NAME: &str = "geometry.ifc";
const MIME: &str = "application/x-step";
pub(crate) const MAXIMUM_BYTES: usize = serializer::MAX_RECEIPT_BYTES;
const MAXIMUM_RELEASE_BYTES: usize = 1 << 19;

/// 🎯️ The explicitly selected geometry object in the authoritative snapshot.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-ifc-geometry")]
#[value(rename_all = "camelCase")]
pub struct ExportIfcGeometry { pub geometry_id: String }

/// 🧭️ The retained producer owns publication; this command has no document mutation.
pub fn handle(_: &ExportIfcGeometry, _: &ArtifactView<'_, Iso16757Snapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation>, Fault> { Ok(Emit::default()) }

#[derive(semio_framework_value::RetireOwned)]
struct Seed {
    source: Option<String>,
    chunks: Option<ArtifactOutputChunks>,
}

/// 🧵️ Projects one selected object and publishes its IFC receipt under the held source claim.
pub struct GeometryIfcWork {
    tool_id: &'static str,
    seed: ControlledRetirement<Seed>,
    position: usize,
    receipt: Option<GeometryReceipt>,
    handoff: Option<DownloadOutputHandoff>,
    publication: DownloadPublication,
    pages_ready: bool,
    closing: bool,
}

impl GeometryIfcWork {
    pub fn new(tool_id: &'static str) -> Self {
        let seed = ControlledRetirement::new(Seed { source: None, chunks: None }).unwrap_or_else(|_| unreachable!());
        Self { tool_id, seed, position: 0, receipt: None, handoff: None, publication: DownloadPublication::default(), pages_ready: false, closing: false }
    }

    fn progress(before: u64, stage: &'static str, cx: &mut StepContext<'_>) -> ArtifactCommandWorkStep<App> {
        if cx.fuel_remaining() == before { ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW } }
        else { cx.set_stage(stage); ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW } }
    }

    fn authority(input: &ArtifactCommandInputs<'_, App>, cx: &StepContext<'_>) -> Result<(), ValueError> {
        crate::static_box::authority(input, cx, [
            "IFC geometry requires the original snapshot read",
            "IFC geometry source binding changed",
            "IFC geometry snapshot read is borrowed",
            "IFC geometry snapshot read is missing",
            "IFC geometry snapshot authority changed",
        ])
    }

    fn selected(object: &GeometryObject) -> Result<GeometryReceipt, ValueError> {
        selected_primitive(object).and_then(GeometryReceipt::new)
            .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))
    }

    fn receipt_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<GeometryReceipt>() + MAXIMUM_BYTES, depth: 1, ..Default::default() }
    }

    fn source_demand(receipt: &GeometryReceipt) -> RetirementDemand {
        let bytes = receipt.as_bytes().len();
        RetirementDemand { copy_bytes: size_of::<Option<String>>() + bytes, capacity_bytes: bytes, release_bytes: bytes, depth: 1, ..Default::default() }
    }

    fn project(&mut self, snapshot: &Iso16757Snapshot, geometry_id: &str, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !cx.retained_work_can_enter(Self::receipt_demand()) || !cx.charge_work_unit() { return Ok(()); }
        let Some((id, object)) = snapshot.geometry.objects.get_index(self.position) else {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "selected IFC geometry does not exist").into());
        };
        if id == geometry_id {
            let receipt = Self::selected(object)?;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<GeometryReceipt>() + receipt.as_bytes().len(), ..Default::default() })?;
            self.receipt = Some(receipt);
        } else {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<usize>(), ..Default::default() })?;
            self.position += 1;
        }
        Ok(())
    }

    fn prepare_source(seed: &mut Seed, receipt: &GeometryReceipt, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let demand = Self::source_demand(receipt);
        if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(()); }
        let text = std::str::from_utf8(receipt.as_bytes()).map_err(|_| ValueError::invariant("IFC receipt is not UTF-8"))?;
        let source = seed.source.insert(String::new());
        source.try_reserve_exact(text.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "IFC source allocation failed"))?;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: source.capacity(), ..Default::default() })?;
        source.push_str(text);
        Ok(())
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.publication.terminal_is_empty() { return self.publication.close_demands(self.handoff.as_ref(), body); }
        if let Some(handoff) = self.handoff.as_ref().filter(|handoff| !handoff.terminal_is_empty()) { return handoff.close_demands(body); }
        self.seed.next_demand(body)
    }
}

fn selected_primitive(object: &GeometryObject) -> Result<ReceiptPrimitive, &'static str> {
    if !object.parameter_bindings.is_empty() { return Err("IFC geometry receipt does not support parameter bindings"); }
    let Some(GeometryNode::Primitive { kind, parameters }) = &object.shape else {
        return Err("IFC geometry receipt requires a static root primitive");
    };
    let read = |key| parameters.get(key).copied().ok_or("IFC geometry primitive dimension is missing");
    let primitive = match kind.as_str() {
        "box" => ReceiptPrimitive::Box(crate::static_box::xyz(object).map_err(crate::static_box::BoxFault::ifc_message)?),
        "cylinder" if parameters.len() == 2 => ReceiptPrimitive::Cylinder { radius: read("radius")?, height: read("height")? },
        "sphere" if parameters.len() == 1 => ReceiptPrimitive::Sphere { radius: read("radius")? },
        "cylinder" | "sphere" => return Err("IFC geometry primitive has the wrong number of dimensions"),
        _ => return Err("IFC geometry receipt requires a box, cylinder or sphere"),
    };
    if !primitive.is_valid() { return Err("positive finite primitive dimensions required"); }
    Ok(primitive)
}

/// 🔎️ Checks whether the editor can export this object's selected body.
pub(crate) fn supports_ifc_geometry(object: &GeometryObject) -> bool {
    selected_primitive(object).is_ok()
}

impl ArtifactCommandWork<App> for GeometryIfcWork {
    fn tool_id(&self) -> &'static str { self.tool_id }
    fn extent(&self, command: &Iso16757Command, _: &Iso16757Snapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        matches!(command, Iso16757Command::ExportIfcGeometry(_)).then_some(1)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(handoff) = &self.handoff {
            if !self.seed.terminal_is_empty() { return self.seed.next_demand(body); }
            return if self.pages_ready { self.publication.next_demand(handoff, body) } else { handoff.next_demand() };
        }
        let Some(receipt) = &self.receipt else { return Ok(Self::receipt_demand()); };
        let seed = self.seed.original().ok_or_else(|| ValueError::invariant("IFC receipt seed is closed"))?;
        match (&seed.source, &seed.chunks) {
            (None, _) => Ok(Self::source_demand(receipt)),
            (_, None) => ArtifactOutputChunks::original_birth_demands(MAXIMUM_BYTES),
            (Some(source), Some(chunks)) => Ok(DownloadOutputHandoff::admission_demand(source, chunks)?.unwrap_or_default()),
        }
    }

    fn step(&mut self, _: &ArtifactCommandInputs<'_, App>, _: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        Err(ValueError::invariant("IFC geometry export requires original claimed completion").into())
    }

    fn uses_claimed_completion(&self) -> bool { true }

    fn step_with_completion(&mut self, input: &ArtifactCommandInputs<'_, App>, completion: &ArtifactToolCompletion<App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC geometry export cancelled").into()); }
        Self::authority(input, cx)?;
        let Iso16757Command::ExportIfcGeometry(command) = input.command else { return Err(ValueError::invariant("IFC geometry command changed").into()); };
        let geometry_id = command.geometry_id.as_str();
        if geometry_id.is_empty() || geometry_id.len() > 1024 || geometry_id.chars().count() > 256 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "IFC geometry identifier is outside its schema bounds").into());
        }
        let before = cx.fuel_remaining();
        let stage = if let Some(handoff) = &mut self.handoff {
            if !self.seed.terminal_is_empty() {
                let demand = self.seed.next_demand(cx.retained_grant().maximum_copy_bytes)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| self.seed.step(effect.grant().maximum_copy_bytes, effect))?;
                "ifc-geometry-pages"
            } else if !self.pages_ready {
                self.pages_ready = handoff.step(cx)? == DownloadOutputStep::Ready;
                "ifc-geometry-pages"
            } else {
                if self.publication.advance(handoff, completion, cx)? {
                    return Ok(ArtifactCommandWorkStep::Progress { stage: "ifc-geometry-publication", preview: PREVIEW });
                }
                "ifc-geometry-publication"
            }
        } else if let Some(receipt) = &self.receipt {
            let seed = self.seed.original_mut().ok_or_else(|| ValueError::invariant("IFC receipt seed is closed"))?;
            if seed.source.is_none() {
                Self::prepare_source(seed, receipt, cx)?;
            } else if seed.chunks.is_none() {
                ArtifactOutputChunks::original_birth_admit(MAXIMUM_BYTES, &mut seed.chunks, cx)?;
            } else {
                let limit = MAXIMUM_RELEASE_BYTES.min(cx.original_source_total_grant().maximum_release_bytes);
                DownloadOutputHandoff::admit_named(&mut seed.source, &mut seed.chunks, &mut self.handoff, NAME, MIME, MAXIMUM_BYTES, limit, cx)?;
            }
            "ifc-geometry-pages"
        } else {
            self.project(input.snapshot, geometry_id, cx)?;
            "ifc-geometry"
        };
        Ok(Self::progress(before, stage, cx))
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(handoff) = &mut self.handoff { handoff.begin_close(); }
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.seed.terminal_is_empty() && self.publication.terminal_is_empty()
            && self.handoff.as_ref().is_none_or(DownloadOutputHandoff::terminal_is_empty)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demands(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.depth) }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let before = cx.retained_progress();
        let reserved_before = cx.reserved_return_progress();
        let fuel = cx.fuel_remaining();
        if !self.publication.terminal_is_empty() {
            cx.with_original_retirement(|cx| self.publication.advance_close(self.handoff.as_mut(), cx))?;
        } else if let Some(handoff) = self.handoff.as_mut().filter(|handoff| !handoff.terminal_is_empty()) {
            handoff.close_step(cx)?;
        } else {
            let demand = self.seed.next_demand(cx.retained_grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.seed.step(effect.grant().maximum_copy_bytes, effect))?;
        }
        let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } }
            else if progress == RetainedCloneProgress::default() && cx.fuel_remaining() == fuel { InteractiveJobCloseStep::Blocked }
            else { InteractiveJobCloseStep::Pending { progress } })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
