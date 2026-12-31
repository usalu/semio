//! 📦️ Private, paid assembly of one editable Photoshop mutation batch.
use super::{RasterPsdNameError, RasterPsdNameWork, RasterPsdRecordAssetError, RasterPsdRecordAssets, RasterPsdRecordAssetsResult};
use super::super::{RasterPsdEditableDocument, RasterPsdLayerBuildError, RasterPsdLayerEvent, RasterPsdLayerNames, RasterPsdLayerPlacement, RasterPsdLayerProjection, RasterPsdLayerProjectionError, RasterPsdLayerWork, RASTER_PSD_MAXIMUM_EDITABLE_RECORDS};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, RetireOwned, ValueError};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneClose};
use semio_s_artifact_raster_raster_model::{RasterCanvas, RasterLayerNode, RASTER_OWNED_FIELD_BYTES};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_stdio_psd::PsdError;
use semio_s_artifact_stdio_psd_document_pixels::PsdLayerKind;
use std::mem::size_of;

/// 🪪️ An identity the editor must supply under the active original grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterPsdIdentityRequest { Assets { ordinal: usize, mask: bool }, Layer { ordinal: usize, parent: Option<usize>, pixel: bool, mask: bool } }
/// 🖼️ Already-paid asset identities and the separate equal strings used by layers.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdAssetIdentity { pub asset: String, pub image: String, pub mask_asset: Option<String>, pub mask_image: Option<String> }
/// 🌳️ Already-paid layer and parent identities.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdLayerIdentity { pub id: String, pub parent: Option<(usize, String)> }
#[derive(semio_framework_value::RetireOwned)]
struct Keys { image: String, mask: Option<String> }

/// 🚫️ Refusal retains all original and draft owners for bounded cancellation.
#[derive(Debug)]
pub enum RasterPsdMutationBatchError { Order, Capacity, Incomplete, Stopped, Authority(ValueError), Retirement(OriginalRetirementFailure), Codec(PsdError), Record(RasterPsdRecordAssetError), Name(RasterPsdNameError), Projection(RasterPsdLayerProjectionError), Layer(RasterPsdLayerBuildError) }
impl From<ValueError> for RasterPsdMutationBatchError { fn from(v: ValueError) -> Self { Self::Authority(v) } }
impl From<PsdError> for RasterPsdMutationBatchError { fn from(v: PsdError) -> Self { Self::Codec(v) } }
impl From<RasterPsdRecordAssetError> for RasterPsdMutationBatchError { fn from(v: RasterPsdRecordAssetError) -> Self { Self::Record(v) } }
impl From<RasterPsdNameError> for RasterPsdMutationBatchError { fn from(v: RasterPsdNameError) -> Self { Self::Name(v) } }
impl From<RasterPsdLayerProjectionError> for RasterPsdMutationBatchError { fn from(v: RasterPsdLayerProjectionError) -> Self { Self::Projection(v) } }
impl From<RasterPsdLayerBuildError> for RasterPsdMutationBatchError { fn from(v: RasterPsdLayerBuildError) -> Self { Self::Layer(v) } }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Keys, Output, Fill, Canvas, Scan, Assets, Record, PushPixel, PushMask, Project, NameStart, Name, CloseName, Layer, Build, CloseLayer, PushLayer, Clean, Ready, Stopped }

/// 🧵️ Holds every draft until validated decoding, placement, and scratch retirement finish.
pub struct RasterPsdMutationBatch {
    document: Option<RasterPsdEditableDocument>, canvas: RasterCanvas, limit: usize, count: usize, ordinal: usize,
    keys: Option<Vec<Option<Keys>>>, mutations: Option<Vec<RasterMutation>>, parent_slots: [usize; RASTER_PSD_MAXIMUM_EDITABLE_RECORDS],
    canvas_intent: Option<RasterMutation>, record: Option<RasterPsdRecordAssets>, pixel: Option<RasterMutation>, mask: Option<RasterMutation>,
    projection: Option<RasterPsdLayerProjection>, placement: Option<RasterPsdLayerPlacement>, name_work: Option<RasterPsdNameWork>, name: Option<String>,
    names: Option<RasterPsdLayerNames>, layer_work: Option<RasterPsdLayerWork>, layer: Option<RasterMutation>,
    close: RetainedCloneClose, phase: Phase, cancelling: bool,
}

impl RasterPsdMutationBatch {
    /// 🎟️ Receives the complete admitted document and an optional already-owned canvas intent.
    pub fn new(document: RasterPsdEditableDocument, canvas: RasterCanvas, root_index: usize, limit: usize, canvas_intent: Option<RasterMutation>)
        -> Result<Self, (RasterPsdMutationBatchError, RasterPsdEditableDocument, Option<RasterMutation>)>
    {
        let count = document.len();
        if count == 0 || count > RASTER_PSD_MAXIMUM_EDITABLE_RECORDS || count.checked_mul(3).and_then(|n| n.checked_add(usize::from(canvas_intent.is_some()))).is_none_or(|n| n > 4096) || document.cursor.progress().layer != 0 || document.cursor.progress().phase != 0
            || canvas.validate().is_err() || canvas_intent.as_ref().is_some_and(|m| match m { RasterMutation::ChangeCanvas(row) => row.canvas != canvas, _ => true }) {
            return Err((RasterPsdMutationBatchError::Order, document, canvas_intent));
        }
        let projection = match RasterPsdLayerProjection::new(count, root_index) {
            Ok(value) => value, Err(error) => return Err((error.into(), document, canvas_intent)),
        };
        Ok(Self { document: Some(document), canvas, limit, count, ordinal: 0, keys: Some(Vec::new()), mutations: Some(Vec::new()), parent_slots: [usize::MAX; RASTER_PSD_MAXIMUM_EDITABLE_RECORDS],
            canvas_intent, record: None, pixel: None, mask: None, projection: Some(projection), placement: None, name_work: None, name: None, names: None, layer_work: None, layer: None, close: RetainedCloneClose::vacant(), phase: Phase::Keys, cancelling: false })
    }

    /// 🪪️ Requests only the identity whose parent and pixel requirements are now known.
    pub fn identity_request(&self) -> Option<RasterPsdIdentityRequest> {
        if self.cancelling { return None }
        let document = self.document.as_ref()?;
        match self.phase {
            Phase::Assets => Some(RasterPsdIdentityRequest::Assets { ordinal: self.ordinal, mask: document.event(self.ordinal)?.mask().is_some() }),
            Phase::Layer => { let p = self.placement?; let event = document.event(p.ordinal)?; Some(RasterPsdIdentityRequest::Layer { ordinal: p.ordinal, parent: p.parent, pixel: event.kind() == PsdLayerKind::Pixel, mask: event.mask().is_some() }) },
            _ => None,
        }
    }

    /// 🧭️ Borrows the already-created parent group identity for the pending layer.
    pub fn requested_parent_id(&self) -> Option<&str> {
        let RasterPsdIdentityRequest::Layer { parent: Some(parent), .. } = self.identity_request()? else { return None };
        let mutation = self.mutations.as_ref()?.get(self.parent_slots[parent])?;
        match mutation { RasterMutation::CreateLayer(row) => match row.layer.as_ref() { RasterLayerNode::Group { id, .. } => Some(id), _ => None }, _ => None }
    }

    /// 🚦️ Reports a private batch ready for a single artifact operation.
    pub fn is_ready(&self) -> bool { self.phase == Phase::Ready && !self.cancelling }
    /// 📎️ Borrows the one original encoded source during private assembly.
    pub fn source_bytes(&self) -> &[u8] {
        if let Some(record) = &self.record { record.source_bytes() } else { self.document.as_ref().map_or(&[], RasterPsdEditableDocument::source_bytes) }
    }
    /// 🖼️ Reports the current bounded decoder position while a record is active.
    pub fn cursor_progress(&self) -> Option<semio_s_artifact_stdio_psd_document_pixels::PsdRgb8DocumentProgress> {
        if let Some(record) = &self.record { record.cursor_progress() } else { self.document.as_ref().map(|document| document.cursor.progress()) }
    }
    /// 📊️ Reports the current source ordinal and bounded assembly stage.
    pub fn progress(&self) -> (usize, u8, usize) { (self.ordinal, self.phase as u8, self.mutations.as_ref().map_or(0, Vec::len)) }
    fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 2, ..Default::default() } }
    fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, RasterPsdMutationBatchError> { let g = effect.grant(); Ok(g.maximum_items != 0 && retained_clone_grant_admits(g, demand) && effect.performed(1)?) }
    fn close_demand<T: RetireOwned>(&self, present: bool) -> Result<RetirementDemand, RasterPsdMutationBatchError> { Ok(self.close.next_owner_demands::<T>(present, &None, 256)?) }
    fn close_work<T: RetireOwned>(&self, present: bool) -> Result<u64, RasterPsdMutationBatchError> { Ok(self.close.next_owner_work::<T>(present, &None, 256)?) }
    fn retire<T: RetireOwned>(close: &mut RetainedCloneClose, value: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdMutationBatchError> {
        if close.is_empty() { let turn = close.begin_granted(value, effect); return Ok(turn.result.map_err(RasterPsdMutationBatchError::Authority)?.map_or(RetainedCloneProgress::default(), |step| step.progress())) }
        match close.step_granted(256, effect) { RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneProgress::default()), RetainedWorkPoll::Complete(turn) => Ok(turn.result.map_err(RasterPsdMutationBatchError::Retirement)?.progress()) }
    }

    /// ⛽️ Quotes the next bounded reservation, source action, identity, draft, or retirement.
    pub fn next_demand(&self) -> Result<RetirementDemand, RasterPsdMutationBatchError> {
        if self.cancelling || self.phase == Phase::Clean { return self.cleanup_demand() }
        Ok(match self.phase {
            Phase::Keys => RetirementDemand { copy_bytes: size_of::<Vec<Option<Keys>>>(), capacity_bytes: self.count * size_of::<Option<Keys>>(), depth: 2, ..Default::default() },
            Phase::Output => RetirementDemand { copy_bytes: size_of::<Vec<RasterMutation>>(), capacity_bytes: (self.count * 3 + usize::from(self.canvas_intent.is_some())) * size_of::<RasterMutation>(), depth: 2, ..Default::default() },
            Phase::Fill => Self::fixed(size_of::<Option<Keys>>()),
            Phase::Canvas | Phase::PushPixel | Phase::PushMask | Phase::PushLayer => Self::fixed(size_of::<RasterMutation>() + 2 * size_of::<usize>()),
            Phase::Scan => Self::fixed(size_of::<usize>() + size_of::<semio_s_artifact_stdio_psd_document_pixels::PsdSemanticLayer>()),
            Phase::Assets => Self::fixed(size_of::<RasterPsdAssetIdentity>() + size_of::<RasterPsdRecordAssets>()),
            Phase::Record => self.record.as_ref().expect("record").next_demand()?,
            Phase::Project => Self::fixed(size_of::<RasterPsdLayerPlacement>() + 3 * size_of::<usize>()),
            Phase::NameStart => Self::fixed(size_of::<RasterPsdNameWork>()),
            Phase::Name => self.name_work.as_ref().expect("name").next_demand(),
            Phase::CloseName => return self.close_demand::<RasterPsdNameWork>(self.name_work.is_some()),
            Phase::Layer => Self::fixed(size_of::<RasterPsdLayerIdentity>() + size_of::<RasterPsdLayerNames>() + size_of::<RasterPsdLayerWork>()),
            Phase::Build => self.layer_work.as_ref().expect("layer").next_demand(),
            Phase::CloseLayer => return self.close_demand::<RasterPsdLayerWork>(self.layer_work.is_some()),
            Phase::Ready => Self::fixed(size_of::<Vec<RasterMutation>>()),
            Phase::Clean | Phase::Stopped => RetirementDemand::default(),
        })
    }

    /// 🧮️ Quotes the next indivisible unit of original work.
    pub fn next_work_units(&self) -> Result<u64, RasterPsdMutationBatchError> {
        if self.cancelling || self.phase == Phase::Clean { return self.cleanup_work() }
        Ok(match self.phase {
            Phase::Record => self.record.as_ref().expect("record").next_work_units()?,
            Phase::CloseName => return self.close_work::<RasterPsdNameWork>(self.name_work.is_some()),
            Phase::CloseLayer => return self.close_work::<RasterPsdLayerWork>(self.layer_work.is_some()),
            Phase::Stopped => 0, _ => 1,
        })
    }

    /// 🖼️ Consumes matching asset IDs only when the exact original grant admits their movement.
    pub fn supply_assets(&mut self, input: &mut Option<RasterPsdAssetIdentity>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdMutationBatchError> {
        let Some(RasterPsdIdentityRequest::Assets { ordinal, mask }) = self.identity_request() else { return Err(RasterPsdMutationBatchError::Order) };
        let value = input.as_ref().ok_or(RasterPsdMutationBatchError::Order)?;
        if value.asset.is_empty() || value.asset.len() > RASTER_OWNED_FIELD_BYTES || value.asset != value.image || value.mask_asset.is_some() != mask || value.mask_asset.as_ref().is_some_and(|id| id.is_empty() || id.len() > RASTER_OWNED_FIELD_BYTES) || value.mask_image.as_ref().is_some_and(|id| id.len() > RASTER_OWNED_FIELD_BYTES) || value.mask_image != value.mask_asset { return Err(RasterPsdMutationBatchError::Order) }
        let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
        let RasterPsdAssetIdentity { asset, image, mask_asset, mask_image } = input.take().expect("identity");
        let document = self.document.take().expect("source");
        match RasterPsdRecordAssets::new(document, ordinal, asset, mask_asset, self.limit) {
            Ok(record) => { self.keys.as_mut().expect("keys")[ordinal] = Some(Keys { image, mask: mask_image }); self.record = Some(record); self.phase = Phase::Record; },
            Err((error, document, asset, mask_asset)) => { self.document = Some(document); *input = Some(RasterPsdAssetIdentity { asset, image, mask_asset, mask_image }); return Err(error.into()) },
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 🌳️ Consumes an identity only after validating the exact previously created parent.
    pub fn supply_layer(&mut self, input: &mut Option<RasterPsdLayerIdentity>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdMutationBatchError> {
        let Some(RasterPsdIdentityRequest::Layer { ordinal, parent, pixel, mask }) = self.identity_request() else { return Err(RasterPsdMutationBatchError::Order) };
        let value = input.as_ref().ok_or(RasterPsdMutationBatchError::Order)?;
        if value.id.is_empty() || value.id.len() > RASTER_OWNED_FIELD_BYTES || value.parent.as_ref().map(|(index, _)| *index) != parent { return Err(RasterPsdMutationBatchError::Order) }
        if let Some((parent, id)) = &value.parent {
            let index = self.parent_slots[*parent];
            let valid = self.mutations.as_ref().and_then(|v| v.get(index)).is_some_and(|m| match m { RasterMutation::CreateLayer(row) => matches!(row.layer.as_ref(), RasterLayerNode::Group { id: actual, .. } if actual == id), _ => false });
            if !valid { return Err(RasterPsdMutationBatchError::Order) }
        }
        if self.keys.as_ref().expect("keys")[ordinal].is_some() != pixel || self.keys.as_ref().expect("keys")[ordinal].as_ref().is_some_and(|k| k.mask.is_some() != mask) { return Err(RasterPsdMutationBatchError::Order) }
        let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
        let RasterPsdLayerIdentity { id, parent } = input.take().expect("identity");
        let keys = self.keys.as_mut().expect("keys")[ordinal].take();
        let (image, mask) = keys.map_or((None, None), |keys| (Some(keys.image), keys.mask));
        let names = RasterPsdLayerNames { id, name: self.name.take().expect("decoded name"), parent, image, mask };
        let event = self.document.as_ref().expect("source").event(ordinal).expect("event");
        match RasterPsdLayerWork::new(event, self.placement.expect("placement"), self.canvas, names) {
            Ok(work) => { self.layer_work = Some(work); self.phase = Phase::Build; },
            Err((error, names)) => { self.names = Some(names); return Err(error.into()) },
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// ▶️ Executes one paid reservation, source action, draft, or retirement turn.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdMutationBatchError> {
        if self.cancelling || self.phase == Phase::Clean { return self.cleanup_step(effect) }
        if self.phase == Phase::Stopped { return Err(RasterPsdMutationBatchError::Stopped) }
        if matches!(self.phase, Phase::Ready | Phase::Assets | Phase::Layer) { return Ok(RetainedCloneProgress::default()) }
        match self.phase {
            Phase::Keys | Phase::Output => {
                let demand = self.next_demand()?;
                if demand.capacity_bytes > self.limit { return Err(RasterPsdMutationBatchError::Capacity) }
                if effect.actual().is_some() || !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                let capacity = if self.phase == Phase::Keys {
                    let keys = self.keys.as_mut().expect("keys"); keys.try_reserve_exact(self.count).map_err(|_| RasterPsdMutationBatchError::Capacity)?; keys.capacity() * size_of::<Option<Keys>>()
                } else {
                    let size = self.count * 3 + usize::from(self.canvas_intent.is_some());
                    let mutations = self.mutations.as_mut().expect("mutations"); mutations.try_reserve_exact(size).map_err(|_| RasterPsdMutationBatchError::Capacity)?; mutations.capacity() * size_of::<RasterMutation>()
                };
                *effect.actual() = Some(capacity);
                if capacity > effect.grant().maximum_capacity_bytes || capacity > self.limit { return Err(RasterPsdMutationBatchError::Capacity) }
                self.phase = if self.phase == Phase::Keys { Phase::Output } else { Phase::Fill };
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
            }
            Phase::Fill => {
                let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                let keys = self.keys.as_mut().expect("keys"); keys.push(None);
                if keys.len() == self.count { self.phase = if self.canvas_intent.is_some() { Phase::Canvas } else { Phase::Scan } }
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            }
            Phase::Canvas | Phase::PushPixel | Phase::PushMask | Phase::PushLayer => {
                let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                let value = match self.phase { Phase::Canvas => self.canvas_intent.take(), Phase::PushPixel => self.pixel.take(), Phase::PushMask => self.mask.take(), Phase::PushLayer => self.layer.take(), _ => None }.expect("draft");
                let output = self.mutations.as_mut().expect("mutations");
                if self.phase == Phase::PushLayer { self.parent_slots[self.placement.expect("placement").ordinal] = output.len() }
                output.push(value);
                self.phase = match self.phase { Phase::Canvas => Phase::Scan, Phase::PushPixel if self.mask.is_some() => Phase::PushMask, Phase::PushPixel | Phase::PushMask => { self.ordinal += 1; Phase::Scan }, Phase::PushLayer => Phase::Project, _ => unreachable!() };
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            }
            Phase::Scan => {
                let demand = self.next_demand()?;
                if self.ordinal == self.count {
                    if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                    self.phase = Phase::Project; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
                }
                let doc = self.document.as_mut().expect("source");
                let event = doc.event(self.ordinal).ok_or(RasterPsdMutationBatchError::Order)?;
                if event.kind() == PsdLayerKind::Pixel {
                    if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                    self.phase = Phase::Assets; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
                }
                let (event, cursor) = doc.event_and_cursor(self.ordinal).ok_or(RasterPsdMutationBatchError::Order)?;
                if let Some(receipt) = cursor.skip_group(event, effect)? { self.ordinal += 1; Ok(receipt) } else { Ok(RetainedCloneProgress::default()) }
            }
            Phase::Record => {
                let record = self.record.as_mut().expect("record");
                if !record.is_ready() { return Ok(record.advance(effect)?) }
                let Some((RasterPsdRecordAssetsResult { document, pixel, mask }, receipt)) = record.take_result(effect)? else { return Ok(RetainedCloneProgress::default()) };
                self.record = None; self.document = Some(document); self.pixel = Some(pixel); self.mask = mask; self.phase = Phase::PushPixel; Ok(receipt)
            }
            Phase::Project => {
                let projection = self.projection.as_mut().expect("projection");
                if projection.is_complete() {
                    let demand = Self::fixed(size_of::<usize>()); if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                    self.phase = Phase::Clean; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
                }
                let ordinal = projection.next_ordinal().ok_or(RasterPsdMutationBatchError::Order)?;
                let kind = match self.document.as_ref().expect("source").event(ordinal).ok_or(RasterPsdMutationBatchError::Order)?.kind() { PsdLayerKind::Pixel => RasterPsdLayerEvent::Pixel, PsdLayerKind::GroupStart => RasterPsdLayerEvent::GroupStart, PsdLayerKind::GroupEnd => RasterPsdLayerEvent::GroupEnd };
                let Some((placement, receipt)) = projection.advance(ordinal, kind, effect)? else { return Ok(RetainedCloneProgress::default()) };
                self.ordinal = ordinal;
                if let Some(placement) = placement { self.placement = Some(placement); self.phase = Phase::NameStart }
                Ok(receipt)
            }
            Phase::NameStart => {
                let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                let document = self.document.as_ref().expect("source");
                let event = document.event(self.placement.expect("placement").ordinal).ok_or(RasterPsdMutationBatchError::Order)?;
                self.name_work = Some(RasterPsdNameWork::new(event.name(), document.source_bytes().len())?); self.phase = Phase::Name;
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            }
            Phase::Name => {
                let work = self.name_work.as_mut().expect("name");
                if !work.is_ready() { return Ok(work.advance(self.document.as_ref().expect("source").source_bytes(), effect)?) }
                if let Some((name, receipt)) = work.take(effect)? { self.name = Some(name); self.phase = Phase::CloseName; Ok(receipt) } else { Ok(RetainedCloneProgress::default()) }
            }
            Phase::CloseName => {
                let receipt = Self::retire(&mut self.close, &mut self.name_work, effect)?;
                if self.name_work.is_none() && self.close.is_empty() { self.phase = Phase::Layer } Ok(receipt)
            }
            Phase::Build => {
                let receipt = self.layer_work.as_mut().expect("layer").advance(&mut self.layer, effect)?;
                if self.layer.is_some() { self.phase = Phase::CloseLayer } Ok(receipt)
            }
            Phase::CloseLayer => {
                let receipt = Self::retire(&mut self.close, &mut self.layer_work, effect)?;
                if self.layer_work.is_none() && self.close.is_empty() { self.phase = Phase::PushLayer } Ok(receipt)
            }
            Phase::Assets | Phase::Layer | Phase::Clean | Phase::Ready | Phase::Stopped => unreachable!(),
        }
    }

    /// 📤️ Transfers all asset and ordered layer mutations in one paid move.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Vec<RasterMutation>, RetainedCloneProgress)>, RasterPsdMutationBatchError> {
        if !self.is_ready() { return Err(RasterPsdMutationBatchError::Incomplete) }
        let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(None) }
        let mutations = self.mutations.take().expect("batch"); self.phase = Phase::Stopped;
        Ok(Some((mutations, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🛑️ Cancels private work and begins bounded retirement of every owner.
    pub fn cancel(&mut self) {
        self.cancelling = true;
        if let Some(record) = &mut self.record { record.cancel() }
        if let Some(document) = &mut self.document { document.cursor.cancel() }
        if let Some(name) = &mut self.name_work { name.cancel() }
        if let Some(layer) = &mut self.layer_work { layer.cancel() }
        if let Some(projection) = &mut self.projection { projection.cancel() }
    }

    /// 🧹️ Reports that cancelled work has retired all original and draft owners.
    pub fn is_empty(&self) -> bool {
        self.cancelling && self.record.is_none() && self.close.is_empty() && self.document.is_none() && self.keys.is_none() && self.mutations.is_none() && self.canvas_intent.is_none() && self.pixel.is_none() && self.mask.is_none() && self.projection.is_none() && self.name_work.is_none() && self.name.is_none() && self.names.is_none() && self.layer_work.is_none() && self.layer.is_none()
    }

    fn cleanup_demand(&self) -> Result<RetirementDemand, RasterPsdMutationBatchError> {
        if let Some(record) = &self.record { return if record.is_empty() { Ok(Self::fixed(size_of::<RasterPsdRecordAssets>())) } else { Ok(record.next_demand()?) } }
        if !self.close.is_empty() { return self.close_demand::<RasterPsdNameWork>(false) }
        if self.name_work.is_some() { return self.close_demand::<RasterPsdNameWork>(true) }
        if self.layer_work.is_some() { return self.close_demand::<RasterPsdLayerWork>(true) }
        if self.names.is_some() { return self.close_demand::<RasterPsdLayerNames>(true) }
        if self.name.is_some() { return self.close_demand::<String>(true) }
        if self.pixel.is_some() || self.mask.is_some() || self.layer.is_some() || self.canvas_intent.is_some() { return self.close_demand::<RasterMutation>(true) }
        if self.projection.is_some() { return self.close_demand::<RasterPsdLayerProjection>(true) }
        if self.keys.is_some() { return self.close_demand::<Vec<Option<Keys>>>(true) }
        if self.document.is_some() { return self.close_demand::<RasterPsdEditableDocument>(true) }
        if self.cancelling && self.mutations.is_some() { return self.close_demand::<Vec<RasterMutation>>(true) }
        Ok(Self::fixed(size_of::<usize>()))
    }
    fn cleanup_work(&self) -> Result<u64, RasterPsdMutationBatchError> {
        if let Some(record) = &self.record { return if record.is_empty() { Ok(1) } else { Ok(record.next_work_units()?) } }
        if !self.close.is_empty() { return self.close_work::<RasterPsdNameWork>(false) }
        if self.name_work.is_some() { return self.close_work::<RasterPsdNameWork>(true) }
        if self.layer_work.is_some() { return self.close_work::<RasterPsdLayerWork>(true) }
        if self.names.is_some() { return self.close_work::<RasterPsdLayerNames>(true) }
        if self.name.is_some() { return self.close_work::<String>(true) }
        if self.pixel.is_some() || self.mask.is_some() || self.layer.is_some() || self.canvas_intent.is_some() { return self.close_work::<RasterMutation>(true) }
        if self.projection.is_some() { return self.close_work::<RasterPsdLayerProjection>(true) }
        if self.keys.is_some() { return self.close_work::<Vec<Option<Keys>>>(true) }
        if self.document.is_some() { return self.close_work::<RasterPsdEditableDocument>(true) }
        if self.cancelling && self.mutations.is_some() { return self.close_work::<Vec<RasterMutation>>(true) }
        Ok(1)
    }
    fn cleanup_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdMutationBatchError> {
        if self.record.as_ref().is_some_and(RasterPsdRecordAssets::is_empty) {
            let demand = Self::fixed(size_of::<RasterPsdRecordAssets>()); if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
            self.record = None; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
        }
        if let Some(record) = &mut self.record { return Ok(record.advance(effect)?) }
        if !self.close.is_empty() { return Self::retire(&mut self.close, &mut self.name_work, effect) }
        if self.name_work.is_some() { return Self::retire(&mut self.close, &mut self.name_work, effect) }
        if self.layer_work.is_some() { return Self::retire(&mut self.close, &mut self.layer_work, effect) }
        if self.names.is_some() { return Self::retire(&mut self.close, &mut self.names, effect) }
        if self.name.is_some() { return Self::retire(&mut self.close, &mut self.name, effect) }
        if self.pixel.is_some() { return Self::retire(&mut self.close, &mut self.pixel, effect) }
        if self.mask.is_some() { return Self::retire(&mut self.close, &mut self.mask, effect) }
        if self.layer.is_some() { return Self::retire(&mut self.close, &mut self.layer, effect) }
        if self.canvas_intent.is_some() { return Self::retire(&mut self.close, &mut self.canvas_intent, effect) }
        if self.projection.is_some() { return Self::retire(&mut self.close, &mut self.projection, effect) }
        if self.keys.is_some() { return Self::retire(&mut self.close, &mut self.keys, effect) }
        if self.document.is_some() { return Self::retire(&mut self.close, &mut self.document, effect) }
        if self.cancelling && self.mutations.is_some() { return Self::retire(&mut self.close, &mut self.mutations, effect) }
        if self.cancelling { return Ok(RetainedCloneProgress::default()) }
        let demand = Self::fixed(size_of::<usize>()); if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
        self.phase = Phase::Ready;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

impl Drop for RasterPsdMutationBatch {
    fn drop(&mut self) {
        let empty = self.record.is_none() && self.close.is_empty() && self.document.is_none() && self.keys.is_none() && self.mutations.is_none() && self.canvas_intent.is_none() && self.pixel.is_none() && self.mask.is_none() && self.projection.is_none() && self.name_work.is_none() && self.name.is_none() && self.names.is_none() && self.layer_work.is_none() && self.layer.is_none();
        assert!(empty || std::thread::panicking(), "PSD mutation batch requires transfer or funded cancellation");
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
