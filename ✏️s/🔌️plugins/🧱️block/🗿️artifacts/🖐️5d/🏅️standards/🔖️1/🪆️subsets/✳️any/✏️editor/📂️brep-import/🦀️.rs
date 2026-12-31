//! 📂️ Prepares a bounded original BRep preview for a 5D representation.
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::{ArtifactReservedToolInput, original_media::OriginalMediaLoan};
use semio_s_plugin_block_exchange::BrepDataUrl;
use semio_s_plugin_block_hubs::brep::BrepPickerPreview;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
#[path = "🗂️picker.rs"] mod picker;
pub(super) use picker::{Block5dBrepPickerWork, Block5dBrepPickerJobFactory, contract as picker_contract};
#[path = "🧱️representation.rs"] mod representation;
use representation::BrepRepresentation;
#[path = "📬️publication.rs"] mod publication;
pub(crate) use publication::Block5dPickedBrepWork;
use semio_plugin::original_media::with_picker_original_effect as original_effect;

type Request = semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block5dPlayApp>>;
#[derive(Default)]
pub(super) struct Block5dBrepImportSource { preview: BrepPickerPreview, data: BrepDataUrl, representation: BrepRepresentation, closing: bool }
impl Block5dBrepImportSource {
    fn live<'a>(request: &'a mut Request) -> Result<(&'a mut semio_plugin::original_media::RawMediaInput, OriginalMediaLoan<'a>), OriginalTurnFailure> {
        let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_mut() else { return Err(ValueError::invariant("BRep import requires original picker").into()); };
        let issued = input.loan();
        let live = OriginalMediaLoan { operation_id: issued.operation_id, generation: issued.generation, instance_id: request.app_instance_id, document_id: &request.parent_document_id, base_revision: &request.canonical_base_revision };
        Ok((input, live))
    }
    pub(super) fn step_request(&mut self, request: &mut Request, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let (input, live) = Self::live(request)?;
        self.preview.step_source(input, live, cx)
    }
    pub(super) fn prepare_mutation(&mut self, request: &mut Request, output: &mut Option<Block5dMutation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Ok(false); }
        let (input, live) = Self::live(request)?;
        if self.data.url().is_some() {
            if !self.preview.step_source(input, live, cx)? { return Ok(false); }
        } else if self.data.started() {
            if !self.preview.step_source(input, live, cx)? { return Ok(false); }
            if !self.data.step(self.preview.glb_mut(), cx)? { return Ok(false); }
        } else {
            if !self.preview.step(input, live, cx)? { return Ok(false); }
            if !self.preview.publish_preview(input, live, cx)? { return Ok(false); }
            if !self.data.step(self.preview.glb_mut(), cx)? { return Ok(false); }
        }
        let label = self.preview.label().ok_or_else(|| ValueError::invariant("BRep preview lost its label"))?;
        self.representation.step(request.snapshot.as_ref(), label, &mut self.data, output, cx)
    }
    pub(super) fn begin_close(&mut self) { self.closing = true; self.preview.begin_close(); }
    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.representation.terminal_is_empty() { return self.representation.close_demand(body); }
        if !self.data.terminal_is_empty() { return self.data.close_demand(body); }
        self.preview.close_demand(body)
    }
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        if !self.representation.terminal_is_empty() { return self.representation.close_step(cx); }
        if !self.data.terminal_is_empty() { return self.data.close_step(cx); }
        self.preview.close_step(cx)
    }
    pub(super) fn terminal_is_empty(&self) -> bool { self.closing && self.representation.terminal_is_empty() && self.data.terminal_is_empty() && self.preview.terminal_is_empty() }
}
