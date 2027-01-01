//! 🧾️ Drives the original Photoshop file into one complete private Raster transaction.
use super::{PsdFileAdmission, PsdFileAdmissionStep, PsdFileIdentity, PsdFileIdentityWork};
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    retained_clone::{retained_clone_grant_admits, RetainedCloneClose}, RetainedAllocationEffect,
    RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError,
    ValueRefusalKind,
};
use semio_s_artifact_raster_raster_io_psd::{
    RasterPsdAssetIdentity, RasterPsdEditableDocument, RasterPsdIdentityRequest,
    RasterPsdLayerIdentity, RasterPsdMutationBatch, RasterPsdMutationBatchError,
};
use semio_s_artifact_raster_raster_model::RasterCanvas;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use std::mem::size_of;

const MAXIMUM_ASSET_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy)]
enum Field { Layer, Image, Mask, Reference(usize), Parent }

impl Field {
    fn borrow<'a>(self, previous: &'a [Option<String>], batch: &'a RasterPsdMutationBatch) -> Result<PsdFileIdentity<'a>, ValueError> {
        Ok(match self {
            Self::Layer => PsdFileIdentity::Layer,
            Self::Image => PsdFileIdentity::Image,
            Self::Mask => PsdFileIdentity::Mask,
            Self::Reference(index) => PsdFileIdentity::Reference(previous[index].as_deref().ok_or_else(|| ValueError::invariant("PSD asset key is unavailable"))?),
            Self::Parent => PsdFileIdentity::Reference(batch.requested_parent_id().ok_or_else(|| ValueError::invariant("PSD group is unavailable for its child"))?),
        })
    }
}

/// 🧭️ Reports which owner the chooser should advance next.
pub enum PsdFileTransactionStep {
    Bitmap,
    Pending,
    Prepared(u32, u32),
    Complete,
}

/// 🚦️ Reports a phase suitable for localized chooser feedback.
#[derive(Clone, Copy)]
pub enum PsdFileTransactionPhase {
    Reading,
    Layers,
    Publication,
}

/// 📋️ Retains source, identities and draft mutations until the full batch can move.
#[derive(Default)]
pub struct PsdFileTransaction {
    admission: PsdFileAdmission,
    document: Option<RasterPsdEditableDocument>,
    batch: Option<Box<RasterPsdMutationBatch>>,
    identity: PsdFileIdentityWork,
    fields: [Option<String>; 4],
    assets: Option<RasterPsdAssetIdentity>,
    layer: Option<RasterPsdLayerIdentity>,
    canvas: Option<RasterMutation>,
    close: RetainedCloneClose,
}

fn batch_error(error: RasterPsdMutationBatchError) -> ValueError {
    match error {
        RasterPsdMutationBatchError::Authority(error) => error,
        RasterPsdMutationBatchError::Capacity => ValueError::literal(ValueRefusalKind::OwnershipLimit, "PSD exceeds its import limit"),
        _ => ValueError::literal(ValueRefusalKind::InvalidValue, "PSD layers cannot be imported"),
    }
}

fn demand(copy_bytes: usize, capacity_bytes: usize, release_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, capacity_bytes, release_bytes, depth: 2, ..Default::default() }
}

fn funded(cx: &StepContext<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    let ceiling = cx.original_turn_ceiling().0;
    if ceiling.maximum_items == 0 || !retained_clone_grant_admits(ceiling, demand) {
        return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "PSD import exceeds the original grant"));
    }
    let grant = cx.retained_grant();
    Ok(!cx.is_cancelled() && !cx.should_yield() && grant.maximum_items != 0
        && retained_clone_grant_admits(grant, demand) && cx.fuel_remaining() >= work)
}

impl PsdFileTransaction {
    /// ⏱️ Reports which phase owns the original work while the chooser waits.
    pub fn phase(&self) -> PsdFileTransactionPhase {
        match self.batch.as_deref() {
            Some(batch) if batch.is_ready() => PsdFileTransactionPhase::Publication,
            Some(_) => PsdFileTransactionPhase::Layers,
            None => PsdFileTransactionPhase::Reading,
        }
    }

    /// ⛽️ Quotes the next owner transfer, allocation, or decoder interval before work.
    pub fn next_demand(&self, input: Option<&[u8]>) -> Result<RetirementDemand, ValueError> {
        if let Some(batch) = &self.batch {
            if let Some((_, identity)) = self.next_identity(batch) {
                return Ok(PsdFileIdentityWork::demand(&identity.borrow(&self.fields, batch)?));
            }
            if let Some((_, need)) = self.identity_shape(batch) { return Ok(need); }
            return batch.next_demand().map_err(batch_error);
        }
        if self.document.is_some() {
            return Ok(Self::begin_demand());
        }
        Ok(self.admission.next_demand(input))
    }

    fn next_identity(&self, batch: &RasterPsdMutationBatch) -> Option<(usize, Field)> {
        let missing = |index: usize| self.fields[index].is_none();
        match batch.identity_request() {
            Some(RasterPsdIdentityRequest::Assets { mask, .. }) if self.assets.is_none() => {
                if missing(0) { Some((0, Field::Image)) }
                else if missing(1) { Some((1, Field::Reference(0))) }
                else if mask && missing(2) { Some((2, Field::Mask)) }
                else if mask && missing(3) { Some((3, Field::Reference(2))) }
                else { None }
            }
            Some(RasterPsdIdentityRequest::Layer { parent, .. }) if self.layer.is_none() => {
                if missing(0) { Some((0, Field::Layer)) }
                else if parent.is_some() && missing(1) { Some((1, Field::Parent)) }
                else { None }
            }
            _ => None,
        }
    }

    fn identity_shape(&self, batch: &RasterPsdMutationBatch) -> Option<(RasterPsdIdentityRequest, RetirementDemand)> {
        let request = batch.identity_request()?;
        let copy = match request {
            RasterPsdIdentityRequest::Assets { .. } if self.assets.is_none() => size_of::<[Option<String>; 4]>() + size_of::<RasterPsdAssetIdentity>(),
            RasterPsdIdentityRequest::Layer { .. } if self.layer.is_none() => 2 * size_of::<Option<String>>() + size_of::<RasterPsdLayerIdentity>(),
            _ => return None,
        };
        Some((request, demand(copy, 0, 0)))
    }

    fn shape_identity(&mut self, request: RasterPsdIdentityRequest, need: RetirementDemand, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdMutationBatchError> {
        if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
        match request {
            RasterPsdIdentityRequest::Assets { .. } => self.assets = Some(RasterPsdAssetIdentity {
                asset: self.fields[0].take().unwrap(), image: self.fields[1].take().unwrap(),
                mask_asset: self.fields[2].take(), mask_image: self.fields[3].take(),
            }),
            RasterPsdIdentityRequest::Layer { parent, .. } => self.layer = Some(RasterPsdLayerIdentity {
                id: self.fields[0].take().unwrap(), parent: parent.zip(self.fields[1].take()),
            }),
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, ..Default::default() })
    }

    /// ⏭️ Advances one original stage and leaves prepared source dimensions available.
    pub fn advance(&mut self, input: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<PsdFileTransactionStep, OriginalTurnFailure> {
        if let Some(batch) = self.batch.as_ref() {
            if batch.is_ready() {
                return Ok(PsdFileTransactionStep::Complete);
            }
            self.advance_batch(cx)?;
            return Ok(PsdFileTransactionStep::Pending);
        }
        if let Some(document) = &self.document {
            let (width, height) = document.cursor.extent().ok_or_else(|| ValueError::invariant("PSD dimensions disappeared before placement"))?;
            return Ok(PsdFileTransactionStep::Prepared(width, height));
        }
        match self.admission.advance(input, cx)? {
            PsdFileAdmissionStep::Bitmap => Ok(PsdFileTransactionStep::Bitmap),
            PsdFileAdmissionStep::Pending => Ok(PsdFileTransactionStep::Pending),
            PsdFileAdmissionStep::Editable => {
                self.admission.transfer_document(&mut self.document, cx)?;
                Ok(PsdFileTransactionStep::Pending)
            }
        }
    }

    fn begin_demand() -> RetirementDemand {
        demand(size_of::<RasterPsdEditableDocument>() + size_of::<RasterPsdMutationBatch>(), size_of::<RasterPsdMutationBatch>(), 0)
    }

    /// 🧱️ Places the entire PSD relative to its canvas with a funded private batch owner.
    pub fn begin(&mut self, canvas: RasterCanvas, root_index: usize, asset_slots: usize, change_canvas: Option<RasterMutation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let need = Self::begin_demand();
        if self.batch.is_some() || self.document.is_none() || self.canvas.is_some() {
            return Err(ValueError::invariant("PSD batch was begun without its prepared document").into());
        }
        if self.document.as_ref().unwrap().required_asset_count() > asset_slots {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "PSD exceeds the document's available layer and mask assets").into());
        }
        if !funded(cx, need, 1)? {
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(1)? {
                return Ok::<_, ValueError>(RetainedCloneProgress::default());
            }
            match RasterPsdMutationBatch::new(self.document.take().unwrap(), canvas, root_index, MAXIMUM_ASSET_BYTES, change_canvas) {
                Ok(batch) => {
                    self.batch = Some(Box::new(batch));
                    *effect.actual() = Some(need.capacity_bytes);
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, retained_capacity_bytes: need.capacity_bytes, ..Default::default() })
                }
                Err((error, document, canvas)) => {
                    self.document = Some(document);
                    self.canvas = canvas;
                    Err(batch_error(error))
                }
            }
        })? else { return Ok(false) };
        cx.consume_work(spent);
        match result {
            Ok(progress) => cx.consume_retained(progress)?,
            Err(error) => {
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, ..Default::default() })?;
                return Err(error.into());
            }
        }
        Ok(self.batch.is_some())
    }

    fn advance_batch(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let batch = self.batch.as_deref().ok_or_else(|| ValueError::invariant("PSD batch is unavailable"))?;
        if let Some((index, field)) = self.next_identity(batch) {
            let (previous, next) = self.fields.split_at_mut(index);
            self.identity.step(field.borrow(previous, batch)?, &mut next[0], cx)?;
            return Ok(());
        }
        let shape = self.identity_shape(batch);
        let (need, work) = match shape {
            Some((_, need)) => (need, 1),
            None => (batch.next_demand().map_err(batch_error)?, batch.next_work_units().map_err(batch_error)?),
        };
        if !funded(cx, need, work)? { return Ok(()) }
        let grant = cx.retained_grant();
        let Some(((result, capacity), spent)) = cx.with_original_source_effect(grant, |_, effect| {
            let result = if let Some((request, need)) = shape {
                self.shape_identity(request, need, effect)
            } else {
                let batch = self.batch.as_deref_mut().unwrap();
                match batch.identity_request() {
                    Some(RasterPsdIdentityRequest::Assets { .. }) => batch.supply_assets(&mut self.assets, effect),
                    Some(RasterPsdIdentityRequest::Layer { .. }) => batch.supply_layer(&mut self.layer, effect),
                    None => batch.advance(effect),
                }
            };
            (result, effect.actual().unwrap_or(0))
        })? else { return Ok(()) };
        cx.consume_work(spent);
        match result {
            Ok(progress) => cx.consume_retained(progress)?,
            Err(error) => {
                if spent != 0 || capacity != 0 {
                    cx.consume_retained(RetainedCloneProgress {
                        copied_items: 1, copied_bytes: need.copy_bytes,
                        retained_capacity_bytes: capacity, ..Default::default()
                    })?;
                }
                return Err(batch_error(error).into());
            }
        }
        Ok(())
    }

    /// 📤️ Transfers only the complete ordered transaction into the chooser's publication slot.
    pub fn transfer_mutations(&mut self, output: &mut Option<Vec<RasterMutation>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let batch = self.batch.as_deref_mut().filter(|batch| batch.is_ready())
            .ok_or_else(|| ValueError::invariant("PSD mutation batch is incomplete"))?;
        if output.is_some() { return Err(ValueError::invariant("PSD publication destination is occupied").into()) }
        let need = batch.next_demand().map_err(batch_error)?;
        if !funded(cx, need, 1)? { return Ok(false) }
        let grant = cx.retained_grant();
        let Some((result, spent)) = cx.with_original_source_effect(grant, |_, effect| batch.take_result(effect))? else { return Ok(false) };
        cx.consume_work(spent);
        if let Some((mutations, receipt)) = result.map_err(batch_error)? {
            *output = Some(mutations);
            cx.consume_retained(receipt)?;
        }
        Ok(output.is_some())
    }

    /// 🛑️ Cancels private work and keeps original owned buffers available for bounded retirement.
    pub fn cancel(&mut self) {
        self.admission.cancel();
        if let Some(batch) = self.batch.as_deref_mut() { batch.cancel() }
    }

    /// 🧹️ Checks whether the complete private transaction owner has been retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.batch.is_none() && self.document.is_none() && self.canvas.is_none()
            && self.fields.iter().all(Option::is_none) && self.assets.is_none() && self.layer.is_none()
            && self.close.is_empty() && self.admission.terminal_is_empty()
    }

    /// 📋️ Quotes the next retirement action for the batch, identity, or original source owner.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(batch) = &self.batch {
            return if batch.is_empty() {
                Ok(demand(size_of::<Option<Box<RasterPsdMutationBatch>>>(), 0, size_of::<RasterPsdMutationBatch>()))
            } else {
                batch.next_demand().map_err(batch_error)
            };
        }
        if !self.close.is_empty() { return self.close.demands(body) }
        if self.document.is_some() { return self.close.next_owner_demands::<RasterPsdEditableDocument>(true, &None, body) }
        if self.canvas.is_some() { return self.close.next_owner_demands::<RasterMutation>(true, &None, body) }
        if self.assets.is_some() { return self.close.next_owner_demands::<RasterPsdAssetIdentity>(true, &None, body) }
        if self.layer.is_some() { return self.close.next_owner_demands::<RasterPsdLayerIdentity>(true, &None, body) }
        if self.fields.iter().any(Option::is_some) { return self.close.next_owner_demands::<String>(true, &None, body) }
        self.admission.close_demands(body)
    }

    /// 🧺️ Performs one paid retirement turn without publishing any partly built layer.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let need = self.close_demands(body)?;
        let step = close_original_effect_step(cx, need, |effect| self.close_turn(body, need, effect))?;
        let progress = step.progress();
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress } }
            else { InteractiveJobCloseStep::Pending { progress } })
    }

    pub(super) fn close_turn(&mut self, body: usize, need: RetirementDemand, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        if let Some(batch) = self.batch.as_deref_mut() {
            let result = if batch.is_empty() {
                effect.performed(1).map(|admitted| {
                    let progress = if admitted {
                        self.batch = None;
                        RetainedCloneProgress { copied_items: 1, copied_bytes: need.copy_bytes, released_bytes: need.release_bytes, ..Default::default() }
                    } else { Default::default() };
                    RetainedCloneStep::Progress(progress)
                })
            } else {
                batch.advance(effect).map(RetainedCloneStep::Progress).map_err(batch_error)
            };
            return RetirementPollExit::settle(effect, result.map_err(Into::into));
        }
        if !self.close.is_empty() { return self.close.step_granted(body, effect) }
        let result = if self.document.is_some() {
            self.close.begin_granted(&mut self.document, effect)
        } else if self.canvas.is_some() {
            self.close.begin_granted(&mut self.canvas, effect)
        } else if self.assets.is_some() {
            self.close.begin_granted(&mut self.assets, effect)
        } else if self.layer.is_some() {
            self.close.begin_granted(&mut self.layer, effect)
        } else if let Some(field) = self.fields.iter_mut().find(|field| field.is_some()) {
            self.close.begin_granted(field, effect)
        } else {
            return self.admission.close_step(body, effect);
        };
        RetirementPollExit::settle(effect, result.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
