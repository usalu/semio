//! 📂️ Receives the picked original BRep under the editor's reserved media loan.

use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::original_media::OriginalMediaLoan;
use semio_s_plugin_block_exchange::BrepDataUrl;
use semio_s_plugin_block_hubs::brep::BrepPickerPreview;

#[path = "🧱️representation/🦀️.rs"]
mod representation;
use representation::BrepRepresentation;
#[path = "📬️publication/🦀️.rs"]
mod publication;
pub(crate) use publication::Block3dPickedBrepWork;

#[derive(Default)]
pub(super) struct Block3dBrepImportSource {
    preview: BrepPickerPreview,
    data_url: BrepDataUrl,
    representation: BrepRepresentation,
}

impl Block3dBrepImportSource {
    fn step_request(
        &mut self,
        request: &mut semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block3dPlayApp>>,
        cx: &mut StepContext<'_>,
        prepare_preview: bool,
    ) -> Result<bool, OriginalTurnFailure> {
        use semio_plugin::ArtifactReservedToolInput;

        let Some(ArtifactReservedToolInput::OriginalPicker { input }) = request.input.as_mut() else {
            return Err(ValueError::invariant("BRep import requires the reserved original picker").into());
        };
        let issued = input.loan();
        let live = OriginalMediaLoan {
            operation_id: issued.operation_id,
            generation: issued.generation,
            instance_id: request.app_instance_id,
            document_id: &request.parent_document_id,
            base_revision: &request.canonical_base_revision,
        };
        if prepare_preview {
            if !self.preview.step(input, live, cx)? { return Ok(false); }
            self.preview.publish_preview(input, live, cx)
        } else { self.preview.step_source(input, live, cx) }
    }

    fn step_data_url_request(
        &mut self,
        request: &mut semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block3dPlayApp>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.data_url.url().is_some() { return self.step_request(request, cx, false); }
        let prepare_preview = !self.data_url.started();
        if !self.step_request(request, cx, prepare_preview)? { return Ok(false); }
        match self.data_url.step(self.preview.glb_mut(), cx) {
            Ok(ready) => Ok(ready),
            Err(error) => {
                self.begin_close();
                Err(error)
            }
        }
    }

    pub(super) fn prepare_mutation(
        &mut self,
        request: &mut semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block3dPlayApp>>,
        output: &mut Option<semio_s_artifact_block_3d_mutations::Block3dMutation>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.step_data_url_request(request, cx)? { return Ok(false); }
        let label = self.preview.label().ok_or_else(|| ValueError::invariant("BRep data URL has no admitted original"))?;
        match self.representation.step(request.snapshot.as_ref(), label, &mut self.data_url, output, cx) {
            Ok(ready) => Ok(ready),
            Err(error) => {
                self.begin_close();
                Err(error)
            }
        }
    }

    pub(super) fn begin_close(&mut self) { self.preview.begin_close(); }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.preview.has_input_owners() { return self.preview.close_demand(body); }
        if !self.representation.terminal_is_empty() { return self.representation.close_demand(body); }
        if !self.data_url.terminal_is_empty() { return self.data_url.close_demand(body); }
        self.preview.close_demand(body)
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let step = if self.preview.has_input_owners() {
            self.preview.close_step(cx)?
        } else if !self.representation.terminal_is_empty() {
            self.representation.close_step(cx)?
        } else if !self.data_url.terminal_is_empty() {
            self.data_url.close_step(cx)?
        } else {
            self.preview.close_step(cx)?
        };
        Ok(if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: step.progress() }
        } else {
            InteractiveJobCloseStep::Pending { progress: step.progress() }
        })
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.preview.terminal_is_empty() && self.data_url.terminal_is_empty() && self.representation.terminal_is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
