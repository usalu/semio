//! 🖼️ Builds a private single-layer snapshot input from a Photoshop composite.
use super::*;
use semio_framework_job::{admit_original_construction_settled, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionFailure};
use semio_framework_value::{OriginalRetirementPoll, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome, RetirementPollExit};
use semio_s_artifact_raster_raster_import_ingress::{Candidate, PngIngress, RasterCandidateBuilder};
use semio_s_artifact_raster_raster_model::{RasterImagePayload, RasterLayerNode, SemioImageSnapshot};
use semio_s_artifact_raster_raster_mutations::{AddLayerAsset, CreateLayer};

#[derive(Default)]
pub(super) struct BitmapWork {
    decoder: PngIngress,
    builder: RasterCandidateBuilder,
    construction: OriginalConstructionAdmission,
    failure: Option<OriginalConstructionFailure>,
    candidate: Option<Candidate>,
    asset: Option<RasterImagePayload>,
    close: RetainedCloneClose,
}

impl BitmapWork {
    pub(super) fn advance(&mut self, source: &mut Option<Vec<u8>>, canvas: &mut Option<RasterCanvas>, rows: &mut Option<Vec<RasterMutation>>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.decoder.ready() { self.decoder.step(source, cx)?; return Ok(()); }
        if self.candidate.is_none() {
            let image = self.decoder.image.as_ref().ok_or_else(|| invalid("Photoshop composite pixels are absent"))?;
            if semio_s_artifact_raster_raster_import_ingress::image_storage::fitted_extent(image.width, image.height) != (image.width, image.height) {
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Photoshop composite exceeds the editable image extent").into());
            }
            self.builder.step(&mut self.decoder, &mut self.candidate, cx)?;
            return Ok(());
        }
        if self.asset.is_none() {
            let candidate = self.candidate.as_mut().unwrap();
            let image = candidate.1.as_ref().ok_or_else(|| invalid("Photoshop composite image is absent"))?;
            let dimensions = (image.width, image.height);
            let demand = RasterImagePayload::owned_birth_demands();
            let bytes = size_of::<Option<SemioImageSnapshot>>() + size_of::<RasterImagePayload>() + size_of::<Option<RasterCanvas>>();
            admit_original_construction_settled(cx, &mut self.construction, &mut self.asset, OriginalConstructionDemand { items: 1, copy_bytes: bytes + demand.copy_bytes, capacity_bytes: demand.capacity_bytes, release_bytes: 0, depth: demand.depth }, RasterImagePayload::owned_birth_work() + 1, |scope, _| {
                *canvas = Some(RasterCanvas::centered(dimensions.0, dimensions.1));
                let image = candidate.1.take().unwrap();
                let grant = scope.retained_grant();
                let turn = RasterImagePayload::from_owned(image, RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant });
                RetainedWorkOutcome { work: turn.work + 1, result: match turn.result { Ok((asset, mut progress)) => { progress.copied_bytes += bytes; Ok((asset, progress)) }, Err((error, image)) => { candidate.1 = Some(image); Err(error) } } }
            })?;
            return Ok(());
        }
        let capacity = 2 * size_of::<RasterMutation>() + size_of::<RasterLayerNode>();
        let copy = size_of::<Candidate>() + size_of::<Option<RasterImagePayload>>() + capacity;
        let mut done = None;
        admit_original_construction_settled(cx, &mut self.construction, &mut done, OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: capacity, release_bytes: 0, depth: 1 }, 1, |_, _| {
            let (asset_id, _, layer) = self.candidate.take().unwrap();
            let asset = self.asset.take().unwrap();
            *rows = Some(vec![RasterMutation::AddLayerAsset(AddLayerAsset { asset_id, asset }), RasterMutation::CreateLayer(CreateLayer { parent_id: None, index: 0, layer: Box::new(layer) })]);
            RetainedWorkOutcome { result: Ok(((), RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })), work: 1 }
        })?;
        Ok(())
    }

    fn admission(&self) -> Option<&OriginalConstructionAdmission> {
        [&self.construction, &self.builder.construction, &self.decoder.construction].into_iter().find(|value| !value.terminal_is_empty())
    }
    pub(super) fn original_demand(&self) -> Option<RetirementDemand> {
        self.admission().map(|value| if value.failure_untaken() { let demand = value.take_failure_demand(); RetirementDemand { copy_bytes: demand.copy_bytes, depth: demand.depth, ..Default::default() } } else { value.close_demand() })
    }
    pub(super) fn close_original(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let Some(value) = [&mut self.construction, &mut self.builder.construction, &mut self.decoder.construction].into_iter().find(|value| !value.terminal_is_empty()) else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
        if value.failure_untaken() {
            let demand = value.take_failure_demand();
            let moved = value.take_failure_into_step(&mut self.failure, cx)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: if moved { RetainedCloneProgress { copied_items: demand.items, copied_bytes: demand.copy_bytes, ..Default::default() } } else { Default::default() } });
        }
        Ok(InteractiveJobCloseStep::Pending { progress: value.retire_step(cx)?.progress() })
    }
    pub(super) fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.close.is_empty() { return self.close.demands(body); }
        if !self.builder.empty() { return self.builder.close_demands(body); }
        if !self.decoder.empty() { return self.decoder.close_demands(body); }
        if self.failure.is_some() { return self.close.next_owner_demands::<OriginalConstructionFailure>(true, &None, body); }
        if self.candidate.is_some() { return self.close.next_owner_demands::<Candidate>(true, &None, body); }
        self.close.next_owner_demands::<RasterImagePayload>(self.asset.is_some(), &None, body)
    }
    pub(super) fn close(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.close.is_empty() { return self.close.step_granted(body, effect); }
        if !self.builder.empty() { return self.builder.close_step(body, effect); }
        if !self.decoder.empty() { return self.decoder.close_step(body, effect); }
        let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
            if self.failure.is_some() { return Ok(self.close.begin_granted(&mut self.failure, effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))); }
            if self.candidate.is_some() { return Ok(self.close.begin_granted(&mut self.candidate, effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))); }
            if self.asset.is_some() { return Ok(self.close.begin_granted(&mut self.asset, effect).result?.unwrap_or(RetainedCloneStep::Progress(Default::default()))); }
            Ok(RetainedCloneStep::Complete(Default::default()))
        })();
        RetirementPollExit::settle(effect, result)
    }
    pub(super) fn empty(&self) -> bool { self.admission().is_none() && self.builder.empty() && self.decoder.empty() && self.failure.is_none() && self.candidate.is_none() && self.asset.is_none() && self.close.is_empty() }
}
