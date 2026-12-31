//! 🖼️ Private, bounded decoding of a validated Photoshop record.
use super::super::{RasterPsdAsset, RasterPsdAssetWork, RasterPsdCollectedPlane, RasterPsdEditableDocument, RasterPsdPlaneCollector, RasterPsdPlaneError, RasterPsdPlaneKey, RasterPsdPlaneKind};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, RetireOwned, ValueError};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneClose};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_stdio_psd::{PsdError, PsdRect};
use semio_s_artifact_stdio_psd_document_pixels::PsdLayerKind;
use std::mem::size_of;
use semio_s_artifact_stdio_psd_document_pixels::{PsdLayerPage, PsdLayerPageKind};

fn page_matches(page: &PsdLayerPage, key: RasterPsdPlaneKey, offset: usize) -> bool {
    if key.rect.right <= key.rect.left || key.rect.bottom <= key.rect.top { return false }
    let stride = match key.kind { RasterPsdPlaneKind::Rgba => 4, RasterPsdPlaneKind::Mask => 1 };
    let kind = match key.kind { RasterPsdPlaneKind::Rgba => PsdLayerPageKind::Pixels, RasterPsdPlaneKind::Mask => PsdLayerPageKind::Mask };
    let length = page.pixels.len();
    page.layer == key.layer && page.kind == kind && page.rect == key.rect && page.offset == offset
        && length != 0 && length % stride == 0 && length / stride <= 1024
        && key.rect.width().checked_mul(key.rect.height()).is_some_and(|samples| offset.checked_add(length / stride).is_some_and(|end| end <= samples))
}


/// 🚫️ Refusal leaves every source and partial output inside the owner.
#[derive(Debug)]
pub enum RasterPsdRecordAssetError { Order, Page, Stopped, Incomplete, Plane(RasterPsdPlaneError), Codec(PsdError), Authority(ValueError), Retirement(OriginalRetirementFailure) }
impl From<RasterPsdPlaneError> for RasterPsdRecordAssetError { fn from(value: RasterPsdPlaneError) -> Self { Self::Plane(value) } }
impl From<PsdError> for RasterPsdRecordAssetError { fn from(value: PsdError) -> Self { Self::Codec(value) } }
impl From<ValueError> for RasterPsdRecordAssetError { fn from(value: ValueError) -> Self { Self::Authority(value) } }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Cursor, MakeCollector, Reserve, Append, ClosePage, TakePlane, CloseCollector, MakeBuilder, Build, CloseBuilder, Commit, Ready, Stopped }

/// 📦️ A completed record and the same original document for subsequent records.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdRecordAssetsResult { pub document: RasterPsdEditableDocument, pub pixel: RasterMutation, pub mask: Option<RasterMutation> }

/// 🧵️ Builds both asset drafts privately while retaining the original validated document.
pub struct RasterPsdRecordAssets {
    document: Option<RasterPsdEditableDocument>, ordinal: usize, rect: PsdRect, mask_rect: Option<PsdRect>, mask_default: u8, limit: usize,
    pixel_id: Option<String>, mask_id: Option<String>, pixel: Option<RasterMutation>, mask: Option<RasterMutation>,
    page: Option<PsdLayerPage>, page_used: usize, key: Option<RasterPsdPlaneKey>, collector: Option<RasterPsdPlaneCollector>,
    plane: Option<RasterPsdCollectedPlane>, builder: Option<RasterPsdAssetWork>, asset: Option<RasterPsdAsset>,
    close: RetainedCloneClose, phase: Phase, cancelling: bool,
}

impl RasterPsdRecordAssets {
    /// 🎟️ Takes one validated document at the start of its next pixel record.
    pub fn new(document: RasterPsdEditableDocument, ordinal: usize, pixel_id: String, mask_id: Option<String>, limit: usize) -> Result<Self, (RasterPsdRecordAssetError, RasterPsdEditableDocument, String, Option<String>)> {
        let event = document.event(ordinal);
        let valid = event.is_some_and(|event| event.kind() == PsdLayerKind::Pixel && event.mask().is_some() == mask_id.is_some())
            && document.cursor.progress().layer == ordinal && document.cursor.progress().phase == 0;
        if !valid { return Err((RasterPsdRecordAssetError::Order, document, pixel_id, mask_id)) }
        let event = event.expect("validated record");
        let rect = event.rect();
        let mask = event.mask();
        Ok(Self { document: Some(document), ordinal, rect, mask_rect: mask.map(|m| m.rect), mask_default: mask.map_or(0, |m| m.default_color), limit,
            pixel_id: Some(pixel_id), mask_id, pixel: None, mask: None, page: None, page_used: 0, key: None, collector: None, plane: None, builder: None, asset: None,
            close: RetainedCloneClose::vacant(), phase: Phase::Cursor, cancelling: false })
    }

    /// ✅️ Reports that both private drafts and the source are ready for a single paid handoff.
    pub fn is_ready(&self) -> bool { self.phase == Phase::Ready && !self.cancelling }

    /// 📎️ Borrows the one original source throughout the private record.
    pub fn source_bytes(&self) -> &[u8] { self.document.as_ref().map_or(&[], RasterPsdEditableDocument::source_bytes) }

    /// 🖼️ Reports the original decoder’s current layer, page and sample position.
    pub fn cursor_progress(&self) -> Option<semio_s_artifact_stdio_psd_document_pixels::PsdRgb8DocumentProgress> { self.document.as_ref().map(|document| document.cursor.progress()) }

    /// 📊️ Reports the current bounded decoding stage.
    pub fn progress(&self) -> (usize, u8, usize) { (self.ordinal, self.phase as u8, self.page_used) }

    fn closing_demand<T: RetireOwned>(&self, present: bool) -> Result<RetirementDemand, RasterPsdRecordAssetError> { Ok(self.close.next_owner_demands::<T>(present, &None, 256)?) }
    fn closing_work<T: RetireOwned>(&self, present: bool) -> Result<u64, RasterPsdRecordAssetError> { Ok(self.close.next_owner_work::<T>(present, &None, 256)?) }

    /// ⛽️ Quotes the next cursor, transfer, image, or retirement turn.
    pub fn next_demand(&self) -> Result<RetirementDemand, RasterPsdRecordAssetError> {
        if self.cancelling { return self.cancel_demand() }
        let fixed = |bytes| RetirementDemand { copy_bytes: bytes, depth: 2, ..Default::default() };
        Ok(match self.phase {
            Phase::Cursor => { let cursor = &self.document.as_ref().expect("record source").cursor; if cursor.progress().layer > self.ordinal || cursor.progress().done { fixed(size_of::<usize>()) } else if cursor.progress().page_ready { fixed(size_of::<PsdLayerPage>()) } else { cursor.next_demand() } },
            Phase::MakeCollector => fixed(size_of::<RasterPsdPlaneCollector>() + size_of::<RasterPsdPlaneKey>()),
            Phase::Reserve => self.collector.as_ref().expect("collector").reservation(),
            Phase::Append => fixed(4),
            Phase::ClosePage => return self.closing_demand::<PsdLayerPage>(self.page.is_some()),
            Phase::TakePlane => fixed(size_of::<RasterPsdCollectedPlane>()),
            Phase::CloseCollector => return self.closing_demand::<RasterPsdPlaneCollector>(self.collector.is_some()),
            Phase::MakeBuilder => fixed(size_of::<RasterPsdAssetWork>() + size_of::<RasterPsdCollectedPlane>()),
            Phase::Build => self.builder.as_ref().expect("builder").next_demand(),
            Phase::CloseBuilder => return self.closing_demand::<RasterPsdAssetWork>(self.builder.is_some()),
            Phase::Commit => fixed(size_of::<RasterPsdAsset>() + size_of::<RasterMutation>() + size_of::<String>()),
            Phase::Ready => fixed(size_of::<RasterPsdRecordAssetsResult>()),
            Phase::Stopped => RetirementDemand::default(),
        })
    }

    /// 🧮️ Quotes the next indivisible unit of original work.
    pub fn next_work_units(&self) -> Result<u64, RasterPsdRecordAssetError> {
        if self.cancelling { return self.cancel_work() }
        Ok(match self.phase {
            Phase::Cursor => { let cursor = &self.document.as_ref().expect("record source").cursor; if cursor.progress().page_ready { 1 } else { cursor.next_work_units().max(1) } },
            Phase::Build => self.builder.as_ref().expect("builder").next_work_units(),
            Phase::ClosePage => return self.closing_work::<PsdLayerPage>(self.page.is_some()),
            Phase::CloseCollector => return self.closing_work::<RasterPsdPlaneCollector>(self.collector.is_some()),
            Phase::CloseBuilder => return self.closing_work::<RasterPsdAssetWork>(self.builder.is_some()),
            Phase::Stopped => 0, _ => 1,
        })
    }

    fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, RasterPsdRecordAssetError> {
        let grant = effect.grant();
        Ok(grant.maximum_items != 0 && retained_clone_grant_admits(grant, demand) && effect.performed(1)?)
    }

    fn retire<T: RetireOwned>(close: &mut RetainedCloneClose, value: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdRecordAssetError> {
        if close.is_empty() {
            let turn = close.begin_granted(value, effect);
            return Ok(turn.result.map_err(RasterPsdRecordAssetError::Authority)?.map_or(RetainedCloneProgress::default(), |step| step.progress()));
        }
        match close.step_granted(256, effect) {
            RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneProgress::default()),
            RetainedWorkPoll::Complete(turn) => Ok(turn.result.map_err(RasterPsdRecordAssetError::Retirement)?.progress()),
        }
    }

    /// ▶️ Executes at most one cursor, page, image, or original retirement turn.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdRecordAssetError> {
        if self.cancelling { return self.cancel_step(effect) }
        if self.phase == Phase::Stopped { return Err(RasterPsdRecordAssetError::Stopped) }
        if self.phase == Phase::Ready { return Ok(RetainedCloneProgress::default()) }
        match self.phase {
            Phase::Cursor => {
                let cursor = &mut self.document.as_mut().expect("record source").cursor;
                let progress = cursor.progress();
                if progress.layer > self.ordinal || progress.done {
                    if self.pixel.is_none() || self.mask.is_some() != self.mask_rect.is_some() { return Err(RasterPsdRecordAssetError::Incomplete) }
                    let demand = RetirementDemand { copy_bytes: size_of::<usize>(), depth: 2, ..Default::default() };
                    if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                    self.phase = Phase::Ready;
                    return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
                }
                if progress.layer != self.ordinal { return Err(RasterPsdRecordAssetError::Order) }
                if !progress.page_ready { return Ok(cursor.advance(effect)?.1) }
                let Some((page, receipt)) = cursor.take_page(effect)? else { return Ok(RetainedCloneProgress::default()) };
                let kind = match page.kind { PsdLayerPageKind::Pixels => RasterPsdPlaneKind::Rgba, PsdLayerPageKind::Mask => RasterPsdPlaneKind::Mask };
                let rect = match kind { RasterPsdPlaneKind::Rgba => Some(self.rect), RasterPsdPlaneKind::Mask => self.mask_rect };
                let Some(rect) = rect else { self.page = Some(page); return Err(RasterPsdRecordAssetError::Page) };
                let key = RasterPsdPlaneKey { layer: self.ordinal, kind, rect };
                let offset = self.collector.as_ref().map_or(0, RasterPsdPlaneCollector::samples);
                let valid = page_matches(&page, key, offset) && self.key.is_none_or(|old| old == key)
                    && match kind { RasterPsdPlaneKind::Rgba => self.pixel.is_none(), RasterPsdPlaneKind::Mask => self.pixel.is_some() && self.mask.is_none() };
                self.page = Some(page); self.page_used = 0;
                if !valid { return Err(RasterPsdRecordAssetError::Page) }
                self.key = Some(key);
                self.phase = if self.collector.is_some() { Phase::Append } else { Phase::MakeCollector };
                Ok(receipt)
            }
            Phase::MakeCollector => {
                let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                self.collector = Some(RasterPsdPlaneCollector::new(self.key.expect("page key"), self.limit)?); self.phase = Phase::Reserve;
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            }
            Phase::Reserve => {
                let receipt = self.collector.as_mut().expect("collector").reserve(effect)?;
                if receipt.copied_items != 0 { self.phase = Phase::Append } Ok(receipt)
            }
            Phase::Append => {
                let page = self.page.as_ref().expect("page"); let key = self.key.expect("page key");
                let stride = if key.kind == RasterPsdPlaneKind::Rgba { 4 } else { 1 };
                let receipt = self.collector.as_mut().expect("collector").append(key, page.offset + self.page_used, &page.pixels[self.page_used * stride..], effect)?;
                self.page_used += receipt.copied_items;
                if self.page_used * stride == page.pixels.len() { self.phase = Phase::ClosePage } Ok(receipt)
            }
            Phase::ClosePage => {
                let receipt = Self::retire(&mut self.close, &mut self.page, effect)?;
                if self.page.is_none() && self.close.is_empty() {
                    let key = self.key.expect("page key"); let samples = key.rect.width() * key.rect.height();
                    self.phase = if self.collector.as_ref().expect("collector").samples() == samples { Phase::TakePlane } else { Phase::Cursor };
                } Ok(receipt)
            }
            Phase::TakePlane => {
                if let Some((plane, receipt)) = self.collector.as_mut().expect("collector").take(effect)? { self.plane = Some(plane); self.phase = Phase::CloseCollector; Ok(receipt) } else { Ok(RetainedCloneProgress::default()) }
            }
            Phase::CloseCollector => {
                let receipt = Self::retire(&mut self.close, &mut self.collector, effect)?;
                if self.collector.is_none() && self.close.is_empty() { self.phase = Phase::MakeBuilder } Ok(receipt)
            }
            Phase::MakeBuilder => {
                let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                let plane = self.plane.take().expect("completed plane");
                match RasterPsdAssetWork::new(plane, self.rect, self.mask_default, self.limit) {
                    Ok(builder) => { self.builder = Some(builder); self.phase = Phase::Build; },
                    Err((error, plane)) => { self.plane = Some(plane); return Err(error.into()) },
                }
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            }
            Phase::Build => {
                let builder = self.builder.as_mut().expect("builder");
                if !builder.is_ready() { return Ok(builder.advance(effect)?) }
                if let Some((asset, receipt)) = builder.take(effect)? { self.asset = Some(asset); self.phase = Phase::CloseBuilder; Ok(receipt) } else { Ok(RetainedCloneProgress::default()) }
            }
            Phase::CloseBuilder => {
                let receipt = Self::retire(&mut self.close, &mut self.builder, effect)?;
                if self.builder.is_none() && self.close.is_empty() { self.phase = Phase::Commit } Ok(receipt)
            }
            Phase::Commit => {
                let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(RetainedCloneProgress::default()) }
                let kind = self.asset.as_ref().expect("asset").key.kind;
                let id_present = match kind { RasterPsdPlaneKind::Rgba => self.pixel_id.is_some(), RasterPsdPlaneKind::Mask => self.mask_id.is_some() };
                if !id_present { return Err(RasterPsdRecordAssetError::Order) }
                let asset = self.asset.take().expect("asset");
                let id = match kind { RasterPsdPlaneKind::Rgba => self.pixel_id.take(), RasterPsdPlaneKind::Mask => self.mask_id.take() }.expect("validated asset id");
                let mutation = asset.into_add_layer_asset(id);
                match kind { RasterPsdPlaneKind::Rgba => self.pixel = Some(mutation), RasterPsdPlaneKind::Mask => self.mask = Some(mutation) }
                self.key = None; self.phase = Phase::Cursor;
                Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            }
            Phase::Ready | Phase::Stopped => unreachable!(),
        }
    }

    /// 📤️ Moves the original document and both drafts only after the record fully validates.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RasterPsdRecordAssetsResult, RetainedCloneProgress)>, RasterPsdRecordAssetError> {
        if !self.is_ready() { return Err(RasterPsdRecordAssetError::Incomplete) }
        let demand = self.next_demand()?; if !Self::paid(effect, demand)? { return Ok(None) }
        let result = RasterPsdRecordAssetsResult { document: self.document.take().expect("source"), pixel: self.pixel.take().expect("pixel"), mask: self.mask.take() };
        self.phase = Phase::Stopped;
        Ok(Some((result, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🛑️ Cancels decoding while retaining every intermediate for bounded cleanup.
    pub fn cancel(&mut self) {
        self.cancelling = true;
        if let Some(document) = &mut self.document { document.cursor.cancel() }
        if let Some(collector) = &mut self.collector { collector.cancel() }
        if let Some(builder) = &mut self.builder { builder.cancel() }
    }

    /// 🧹️ Reports completion of controlled cancellation.
    pub fn is_empty(&self) -> bool { self.cancelling && self.close.is_empty() && self.document.is_none() && self.page.is_none() && self.collector.is_none() && self.plane.is_none() && self.builder.is_none() && self.asset.is_none() && self.pixel.is_none() && self.mask.is_none() && self.pixel_id.is_none() && self.mask_id.is_none() }

    fn cancel_demand(&self) -> Result<RetirementDemand, RasterPsdRecordAssetError> {
        if !self.close.is_empty() { return self.closing_demand::<PsdLayerPage>(false) }
        if self.page.is_some() { return self.closing_demand::<PsdLayerPage>(true) }
        if self.collector.is_some() { return self.closing_demand::<RasterPsdPlaneCollector>(true) }
        if self.plane.is_some() { return self.closing_demand::<RasterPsdCollectedPlane>(true) }
        if self.builder.is_some() { return self.closing_demand::<RasterPsdAssetWork>(true) }
        if self.asset.is_some() { return self.closing_demand::<RasterPsdAsset>(true) }
        if self.pixel.is_some() || self.mask.is_some() { return self.closing_demand::<RasterMutation>(true) }
        if self.pixel_id.is_some() || self.mask_id.is_some() { return self.closing_demand::<String>(true) }
        self.closing_demand::<RasterPsdEditableDocument>(self.document.is_some())
    }
    fn cancel_work(&self) -> Result<u64, RasterPsdRecordAssetError> {
        if !self.close.is_empty() { return self.closing_work::<PsdLayerPage>(false) }
        if self.page.is_some() { return self.closing_work::<PsdLayerPage>(true) }
        if self.collector.is_some() { return self.closing_work::<RasterPsdPlaneCollector>(true) }
        if self.plane.is_some() { return self.closing_work::<RasterPsdCollectedPlane>(true) }
        if self.builder.is_some() { return self.closing_work::<RasterPsdAssetWork>(true) }
        if self.asset.is_some() { return self.closing_work::<RasterPsdAsset>(true) }
        if self.pixel.is_some() || self.mask.is_some() { return self.closing_work::<RasterMutation>(true) }
        if self.pixel_id.is_some() || self.mask_id.is_some() { return self.closing_work::<String>(true) }
        self.closing_work::<RasterPsdEditableDocument>(self.document.is_some())
    }
    fn cancel_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdRecordAssetError> {
        if !self.close.is_empty() { return Self::retire(&mut self.close, &mut self.page, effect) }
        if self.page.is_some() { return Self::retire(&mut self.close, &mut self.page, effect) }
        if self.collector.is_some() { return Self::retire(&mut self.close, &mut self.collector, effect) }
        if self.plane.is_some() { return Self::retire(&mut self.close, &mut self.plane, effect) }
        if self.builder.is_some() { return Self::retire(&mut self.close, &mut self.builder, effect) }
        if self.asset.is_some() { return Self::retire(&mut self.close, &mut self.asset, effect) }
        if self.pixel.is_some() { return Self::retire(&mut self.close, &mut self.pixel, effect) }
        if self.mask.is_some() { return Self::retire(&mut self.close, &mut self.mask, effect) }
        if self.pixel_id.is_some() { return Self::retire(&mut self.close, &mut self.pixel_id, effect) }
        if self.mask_id.is_some() { return Self::retire(&mut self.close, &mut self.mask_id, effect) }
        Self::retire(&mut self.close, &mut self.document, effect)
    }
}

impl Drop for RasterPsdRecordAssets {
    fn drop(&mut self) {
        let empty = self.close.is_empty() && self.document.is_none() && self.page.is_none() && self.collector.is_none() && self.plane.is_none() && self.builder.is_none() && self.asset.is_none() && self.pixel.is_none() && self.mask.is_none() && self.pixel_id.is_none() && self.mask_id.is_none();
        assert!(empty || std::thread::panicking(), "PSD record assets require transfer or funded cancellation");
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
