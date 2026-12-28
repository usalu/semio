//! 📂️ Receives the picked original BRep under the editor's reserved media loan.

use super::retained_commands::Block3dBrepPageReceiver;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_plugin::original_media::{OriginalGuestMediaInput, OriginalMediaLoan};
use semio_s_plugin_block_hubs::brep::{InlineBrepPreview, InlineBrepReceiving, PreparedSourceCarrier, SemioBrepSnapshot, SourceCarrierPreparation};
use std::mem::ManuallyDrop;

#[path = "🔗️data-url/🦀️.rs"]
mod data_url;
use data_url::BrepDataUrl;
#[path = "🧱️representation/🦀️.rs"]
mod representation;
use representation::BrepRepresentation;

#[derive(Default)]
pub(super) struct Block3dBrepImportSource {
    pages: Block3dBrepPageReceiver,
    bytes: ManuallyDrop<Option<Vec<u8>>>,
    preparation: ManuallyDrop<Option<SourceCarrierPreparation>>,
    prepared: ManuallyDrop<Option<PreparedSourceCarrier>>,
    decoded: ManuallyDrop<Option<SemioBrepSnapshot>>,
    receiving: InlineBrepReceiving,
    geometry: ManuallyDrop<Option<InlineBrepPreview>>,
    glb: ManuallyDrop<Option<Vec<u8>>>,
    data_url: BrepDataUrl,
    representation: BrepRepresentation,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl Block3dBrepImportSource {
    pub(super) fn step_request(
        &mut self,
        request: &mut semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block3dPlayApp>>,
        cx: &mut StepContext<'_>,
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
        self.step(input, live, cx)
    }

    pub(super) fn step<T, const N: usize>(
        &mut self,
        input: &mut OriginalGuestMediaInput<T, N>,
        loan: OriginalMediaLoan<'_>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Ok(false); }
        if cx.is_cancelled() {
            self.begin_close();
            return Ok(false);
        }
        match input.current_input(loan, cx) {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(false),
            Err(error) => {
                self.begin_close();
                return Err(error);
            }
        }
        if self.decoded.is_some() { return Ok(true); }
        if let Some(carrier) = self.prepared.as_ref() {
            if self.receiving.step(carrier, cx)? {
                return self.receiving.take(carrier, &mut self.decoded, cx);
            }
            return Ok(false);
        }
        let generation = cx.generation().0;
        if let Some(preparation) = self.preparation.as_mut() {
            cx.set_stage("brep-prepare");
            if preparation.ready() {
                original_effect(cx, |effect| {
                    let (carrier, progress) = preparation.take(generation, effect)?;
                    *self.prepared = carrier;
                    Ok(progress)
                })?;
            } else {
                original_effect(cx, |effect| preparation.step(generation, effect))?;
            }
            return Ok(false);
        }
        if self.bytes.is_some() {
            cx.set_stage("brep-prepare-admission");
            original_effect(cx, |effect| {
                let (preparation, progress) = SourceCarrierPreparation::start(&mut self.bytes, generation, effect)?;
                *self.preparation = preparation;
                Ok(progress)
            })?;
            return Ok(false);
        }
        cx.set_stage("brep-read");
        if self.pages.step(input, loan, cx)? {
            self.pages.take(input, loan, &mut self.bytes, cx)?;
        }
        Ok(false)
    }

    pub(super) fn step_preview_request(
        &mut self,
        request: &mut semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block3dPlayApp>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.step_request(request, cx)? { return Ok(false); }
        match self.advance_preview(cx) {
            Ok(ready) => Ok(ready),
            Err(error) => {
                self.begin_close();
                Err(error)
            }
        }
    }

    pub(super) fn step_data_url_request(
        &mut self,
        request: &mut semio_plugin::ArtifactReservedToolJobRequest<semio_plugin::EditorApp<super::Block3dPlayApp>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.data_url.url().is_some() {
            return self.step_request(request, cx);
        }
        if !self.data_url.started() {
            if !self.step_preview_request(request, cx)? { return Ok(false); }
        } else if !self.step_request(request, cx)? {
            return Ok(false);
        }
        match self.data_url.step(&mut self.glb, cx) {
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
        let label = self.prepared.as_ref().expect("BRep data URL has an original carrier").claim().source_id();
        match self.representation.step(request.snapshot.as_ref(), label, &mut self.data_url, output, cx) {
            Ok(ready) => Ok(ready),
            Err(error) => {
                self.begin_close();
                Err(error)
            }
        }
    }

    pub(super) fn data_url(&self) -> Option<&str> {
        if self.closing { return None; }
        self.data_url.url()
    }

    fn advance_preview(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.glb.is_some() { return Ok(true); }
        let (Some(carrier), Some(source)) = (self.prepared.as_ref(), self.decoded.as_ref()) else {
            return Ok(false);
        };
        let revision = cx.generation().0;
        cx.set_stage("brep-preview");
        original_effect(cx, |effect| {
            if let Some(geometry) = self.geometry.as_mut() {
                if geometry.ready() {
                    let (glb, progress) = geometry.take(carrier, source, revision, effect)?;
                    *self.glb = glb;
                    return Ok(progress);
                }
                return geometry.step(carrier, source, revision, effect);
            }
            let (geometry, progress) = InlineBrepPreview::admit(carrier, source, revision, effect)?;
            *self.geometry = geometry;
            Ok(progress)
        })?;
        Ok(self.glb.is_some())
    }

    pub(super) fn preview(&self) -> Option<&[u8]> {
        if self.closing { return None; }
        self.glb.as_deref()
    }

    pub(super) fn source(&self) -> Option<(&PreparedSourceCarrier, &SemioBrepSnapshot)> {
        if self.closing { return None; }
        self.prepared.as_ref().zip(self.decoded.as_ref())
    }

    pub(super) fn begin_close(&mut self) {
        self.closing = true;
        self.pages.begin_close();
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.receiving.terminal_is_empty() { return self.receiving.close_demand(body); }
        if !self.pages.terminal_is_empty() { return self.pages.close_demand(body); }
        if !self.retirement.is_empty() { return self.retirement.next_owner_demands::<()>(false, &None, body); }
        if !self.representation.terminal_is_empty() { return self.representation.close_demand(body); }
        if !self.data_url.terminal_is_empty() { return self.data_url.close_demand(body); }
        if self.glb.is_some() { return self.retirement.next_owner_demands::<Vec<u8>>(true, &None, body); }
        if self.geometry.is_some() { return self.retirement.next_owner_demands::<InlineBrepPreview>(true, &None, body); }
        if self.decoded.is_some() { return self.retirement.next_owner_demands::<SemioBrepSnapshot>(true, &None, body); }
        if self.prepared.is_some() { return self.retirement.next_owner_demands::<PreparedSourceCarrier>(true, &None, body); }
        if self.preparation.is_some() { return self.retirement.next_owner_demands::<SourceCarrierPreparation>(true, &None, body); }
        self.retirement.next_owner_demands::<Vec<u8>>(self.bytes.is_some(), &None, body)
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        let step = if !self.receiving.terminal_is_empty() {
            self.receiving.close_step(cx)?
        } else if !self.pages.terminal_is_empty() {
            self.pages.close_step(cx)?
        } else if !self.representation.terminal_is_empty() {
            self.representation.close_step(cx)?
        } else if !self.data_url.terminal_is_empty() {
            self.data_url.close_step(cx)?
        } else if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: Default::default() }
        } else {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.close_demand(body)?;
            close_original_effect_step(cx, demand, |effect| {
                if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
                let turn = if self.glb.is_some() {
                    self.retirement.begin_granted(&mut self.glb, effect)
                } else if self.geometry.is_some() {
                    self.retirement.begin_granted(&mut self.geometry, effect)
                } else if self.decoded.is_some() {
                    self.retirement.begin_granted(&mut self.decoded, effect)
                } else if self.prepared.is_some() {
                    self.retirement.begin_granted(&mut self.prepared, effect)
                } else if self.preparation.is_some() {
                    self.retirement.begin_granted(&mut self.preparation, effect)
                } else {
                    self.retirement.begin_granted(&mut self.bytes, effect)
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                    work: turn.work,
                })
            })?
        };
        Ok(if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: step.progress() }
        } else {
            InteractiveJobCloseStep::Pending { progress: step.progress() }
        })
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.closing && self.receiving.terminal_is_empty() && self.pages.terminal_is_empty()
            && self.retirement.is_empty() && self.decoded.is_none() && self.prepared.is_none()
            && self.preparation.is_none() && self.bytes.is_none() && self.geometry.is_none() && self.glb.is_none() && self.data_url.terminal_is_empty() && self.representation.terminal_is_empty()
    }
}

fn original_effect(
    cx: &mut StepContext<'_>,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>,
) -> Result<(), OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| run(effect))? else {
        return Ok(());
    };
    cx.consume_work(work);
    match result {
        Ok(progress) => cx.consume_retained(progress)?,
        Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
