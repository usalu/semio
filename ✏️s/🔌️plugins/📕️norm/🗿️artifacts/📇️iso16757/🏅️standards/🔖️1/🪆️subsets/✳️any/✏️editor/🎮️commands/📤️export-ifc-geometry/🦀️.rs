//! 📤️ Export one explicit ISO 16757 geometry object as a bounded standalone IFC4 receipt.
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, EditorApp, Emit, Fault, NoConfig, NoConfigMutation, app::ArtifactOutputChunks, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep}};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_2::{GeometryNode, GeometryObject}};
use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
use crate::{Iso16757Command, Iso16757PlayApp, download_pages::DownloadPages, export_faults::ExportFault};
use std::mem::size_of;

use semio_s_artifact_norm_iso16757_ifc_transfer::serializer;
use serializer::{GeometryReceipt, ReceiptPrimitive};

type App = EditorApp<Iso16757PlayApp>;
const PREVIEW: &[u8] = r#"{"en":"Exporting selected geometry","de":"Gewählte Geometrie wird exportiert"}"#.as_bytes();
pub(crate) const NAME: &str = "geometry.ifc";
pub(crate) const MIME: &str = "application/x-step";
pub(crate) const MAXIMUM_BYTES: usize = serializer::MAX_RECEIPT_BYTES;

/// 🎯️ The explicitly selected geometry object in the authoritative snapshot.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-ifc-geometry")]
#[value(rename_all = "camelCase")]
pub struct ExportIfcGeometry { pub geometry_id: String }

/// 🧭️ The retained producer owns publication; this command has no document mutation.
pub fn handle(_: &ExportIfcGeometry, _: &ArtifactView<'_, Iso16757Snapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation>, Fault> { Ok(Emit::default()) }

/// 🧵️ Projects one selected object and publishes its IFC receipt through the job's own output queue.
pub struct GeometryIfcWork {
    tool_id: &'static str,
    position: usize,
    receipt: Option<GeometryReceipt>,
    pages: DownloadPages,
    closing: bool,
}

impl GeometryIfcWork {
    pub fn new(tool_id: &'static str) -> Self {
        Self { tool_id, position: 0, receipt: None, pages: DownloadPages::new(NAME, MIME), closing: false }
    }

    fn selected(object: &GeometryObject) -> Result<GeometryReceipt, ExportFault> {
        selected_primitive(object).and_then(|primitive| GeometryReceipt::new(primitive).map_err(|_| ExportFault::Dimensions))
    }

    fn receipt_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<GeometryReceipt>(), depth: 1, ..Default::default() }
    }

    fn project(&mut self, snapshot: &Iso16757Snapshot, geometry_id: &str, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !cx.retained_work_can_enter(Self::receipt_demand()) || !cx.charge_work_unit() { return Ok(()); }
        let Some((id, object)) = snapshot.geometry.objects.get_index(self.position) else {
            return Err(ExportFault::GeometryMissing.into());
        };
        let copied_bytes = if id == geometry_id {
            self.receipt = Some(Self::selected(object)?);
            size_of::<GeometryReceipt>()
        } else {
            self.position += 1;
            size_of::<usize>()
        };
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })?;
        Ok(())
    }
}

fn selected_primitive(object: &GeometryObject) -> Result<ReceiptPrimitive, ExportFault> {
    if !object.parameter_bindings.is_empty() { return Err(ExportFault::ParameterBindings); }
    let Some(GeometryNode::Primitive { kind, parameters }) = &object.shape else {
        return Err(ExportFault::PrimitiveRequired);
    };
    let read = |key| parameters.get(key).copied().ok_or(ExportFault::Dimensions);
    let primitive = match kind.as_str() {
        "box" => ReceiptPrimitive::Box(crate::static_box::xyz(object)?),
        "cylinder" if parameters.len() == 2 => ReceiptPrimitive::Cylinder { radius: read("radius")?, height: read("height")? },
        "sphere" if parameters.len() == 1 => ReceiptPrimitive::Sphere { radius: read("radius")? },
        "cylinder" | "sphere" => return Err(ExportFault::Dimensions),
        _ => return Err(ExportFault::PrimitiveRequired),
    };
    if !primitive.is_valid() { return Err(ExportFault::Dimensions); }
    Ok(primitive)
}

/// 🔎️ Checks whether the editor can export this object's selected body.
pub(crate) fn supports_ifc_geometry(object: &GeometryObject) -> bool {
    selected_primitive(object).is_ok()
}

impl ArtifactCommandWork<App> for GeometryIfcWork {
    fn tool_id(&self) -> &'static str { self.tool_id }
    fn extent(&self, command: &Iso16757Command, _: &Iso16757Snapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (!self.pages.is_complete() && matches!(command, Iso16757Command::ExportIfcGeometry(_))).then_some(1)
    }

    fn receive_original_output_chunks(&mut self, original: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.pages.receive(original, cx)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, _: usize) -> Result<RetirementDemand, ValueError> {
        self.receipt.as_ref().map_or_else(|| Ok(Self::receipt_demand()), |receipt| self.pages.text_demand(receipt.as_bytes()))
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC geometry export cancelled").into()); }
        crate::static_box::authority(input, cx)?;
        let Iso16757Command::ExportIfcGeometry(command) = input.command else { return Err(ValueError::invariant("IFC geometry command changed").into()); };
        let geometry_id = command.geometry_id.as_str();
        if geometry_id.is_empty() || geometry_id.len() > 1024 || geometry_id.chars().count() > 256 {
            return Err(ExportFault::GeometryId.into());
        }
        let (before, stage) = (cx.fuel_remaining(), if self.receipt.is_some() { "ifc-geometry-pages" } else { "ifc-geometry" });
        cx.set_stage(stage);
        match &self.receipt {
            None => self.project(input.snapshot, geometry_id, cx)?,
            Some(_) if self.pages.is_sealed() => {
                if let Some(download) = self.pages.publish(cx)? { return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() }); }
            }
            Some(receipt) => self.pages.write_text(receipt.as_bytes(), cx)?,
        }
        Ok(if cx.fuel_remaining() == before { ArtifactCommandWorkStep::Pending { stage, preview: PREVIEW } } else { ArtifactCommandWorkStep::Progress { stage, preview: PREVIEW } })
    }

    fn begin_close(&mut self) { self.closing = true; }
    fn terminal_is_empty(&self) -> bool { self.closing && self.pages.terminal_is_empty() }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.pages.close_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.pages.close_demand(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.pages.close_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.pages.close_demand(0)?.depth) }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.closing { self.pages.close_step(cx) } else { Ok(InteractiveJobCloseStep::Blocked) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
