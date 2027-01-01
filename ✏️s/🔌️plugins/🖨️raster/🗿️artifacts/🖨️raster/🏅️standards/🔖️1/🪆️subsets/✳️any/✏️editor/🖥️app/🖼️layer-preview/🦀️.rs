//! 🖼️ Retained exact-session URI delivery for one Layers render.

#[path = "📌️candidate/🦀️.rs"]
pub mod candidate;
#[path = "🗂️cache/🦀️.rs"]
pub mod cache;
#[path = "📨️recipient/🧵️work/🦀️.rs"]
mod private_work;
#[path = "📨️recipient/🦀️.rs"]
pub mod recipient;
use semio_plugin::ArtifactView;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
#[cfg(test)]
use semio_s_artifact_raster_raster_model::RasterImagePayload;
#[cfg(test)]
use semio_s_artifact_raster_raster_editor_thumbnail_work::{RasterThumbnailReady, RasterThumbnailWork};
#[cfg(test)]
use semio_framework_ui_row_thumbnail::IndexedWork;
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin::plugin_app_close_prelude::PublishedAccess;
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_raster_raster_host::{RasterLayerBoundsAuthority, RasterLayerLocator};
use semio_s_artifact_raster_raster_editor_thumbnail_work::{producer::{NAME, SLOT}, session::RasterThumbnailSession};
use semio_ui_contract::{UiText, UiTextOriginalCopy};

struct TextCopy(UiTextOriginalCopy);
semio_framework_value::artifact_retire_leaf!(TextCopy);

struct LayerLocator(RasterLayerLocator);
impl Default for LayerLocator { fn default() -> Self { Self(RasterLayerLocator::new()) } }
semio_framework_value::artifact_retire_leaf!(LayerLocator);

/// 🧵️ Retains binary-search and text-copy progress for the original render source.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct LayersPreviewWork {
    key_pointer: usize,
    key_length: usize,
    lower: usize,
    upper: usize,
    offset: usize,
    found: usize,
    locator: LayerLocator,
    row_pointer: usize,
    copied: usize,
    text_length: usize,
    phase: u8,
    valid: bool,
    copy: Option<TextCopy>,
    text: Option<UiText>,
    #[cfg(test)]
    local: bool,
    #[cfg(test)]
    local_generation: u64,
    #[cfg(test)]
    local_revision: [u8; 32],
    #[cfg(test)]
    local_incarnation: u64,
    #[cfg(test)]
    local_unused: Option<RasterImagePayload>,
    #[cfg(test)]
    local_scan: Option<RasterThumbnailWork>,
    #[cfg(test)]
    local_ready: Option<RasterThumbnailReady>,
    #[cfg(test)]
    local_encoder: Option<IndexedWork>,
}

impl LayersPreviewWork {
    fn finish_without_text(&mut self, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
        cx.consume_fuel(1);
        self.phase = 5;
        self.valid = false;
        Ok(true)
    }

    /// 📏️ Quotes the next fixed metadata action or pending text handoff.
    pub fn demand(&self) -> RetirementDemand {
        #[cfg(test)]
        if self.local { return self.local_demand(); }
        let copy_bytes = if self.phase == 5 && self.text.is_some() {
            2 * std::mem::size_of::<Option<UiText>>()
        } else if self.phase == 3 && self.copy.is_none() {
            std::mem::size_of::<Option<TextCopy>>()
        } else if self.phase == 4 && self.copied >= self.text_length {
            std::mem::size_of::<Option<UiText>>() + std::mem::size_of::<Option<TextCopy>>()
        } else { 64 };
        RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
    }

    /// ⏭️ Advances one original session lookup, comparison, or paid text-copy action.
    pub fn step(&mut self, owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &ArtifactView<'_, RasterSnapshot>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        #[cfg(test)]
        if self.local { return self.step_local(doc, cx); }
        if self.phase == 5 && !self.valid { return Ok(true); }
        let (Some(operation), Some(incarnation)) = (doc.committed_render_operation(), doc.committed_document_incarnation()) else { return self.finish_without_text(cx) };
        let access = owner.with_published_slot(SLOT, NAME, false, cx, |session: &mut RasterThumbnailSession, cx| {
            if self.phase <= 2 {
                if cx.fuel_remaining() < 34 { return Ok(0u8); }
                cx.consume_fuel(33);
                if !session.frontier_matches(operation.generation.0, &operation.canonical_base_revision, incarnation) { return Ok(2); }
            }
            let Some(key) = session.committed_key() else { return Ok(2) };
            if self.phase == 0 {
                let demand = RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                self.key_pointer = key.as_ptr() as usize;
                self.key_length = key.len();
                self.lower = 0;
                self.upper = doc.snapshot.assets.len();
                self.phase = 1;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                return Ok(0);
            }
            if self.key_pointer != key.as_ptr() as usize || self.key_length != key.len() { return Ok(2); }
            if self.phase == 1 {
                let demand = RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                if self.lower == self.upper { self.phase = 5; }
                else {
                    let middle = self.lower + (self.upper - self.lower) / 2;
                    let (candidate, _) = doc.snapshot.assets.entry_at(middle).ok_or_else(|| ValueError::invariant("Raster preview map index disappeared"))?;
                    let target = key.as_bytes();
                    let other = candidate.as_bytes();
                    let comparison = if self.offset < target.len().min(other.len()) {
                        let result = target[self.offset].cmp(&other[self.offset]);
                        if result == std::cmp::Ordering::Equal { self.offset += 1; None } else { Some(result) }
                    } else { Some(target.len().cmp(&other.len())) };
                    if let Some(comparison) = comparison {
                        self.offset = 0;
                        match comparison {
                            std::cmp::Ordering::Less => self.upper = middle,
                            std::cmp::Ordering::Greater => self.lower = middle + 1,
                            std::cmp::Ordering::Equal => { self.found = middle; self.phase = 2; }
                        }
                    }
                }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                return Ok(u8::from(self.phase == 5));
            }
            if self.phase == 2 {
                let locator = &mut self.locator.0;
                let path_work = (locator.depth as u64).saturating_mul(2).saturating_add(2);
                if cx.fuel_remaining() < path_work { return Ok(0); }
                cx.consume_fuel(path_work - 1);
                let node = doc.snapshot.layers.get(locator.root).and_then(|root| RasterLayerBoundsAuthority::layer_at(root, &locator.path[..locator.depth]));
                let mut matches = false;
                let mut advance = true;
                if let Some(RasterLayerNode::Pixel { image_key: Some(candidate), .. }) = node {
                    if locator.frames[locator.depth].phase == 0 {
                        let target = key.as_bytes();
                        let candidate = candidate.as_bytes();
                        if self.offset < target.len().min(candidate.len()) && target[self.offset] == candidate[self.offset] {
                            let demand = RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() };
                            if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                            self.offset += 1;
                            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                            cx.consume_fuel(1);
                            advance = false;
                        } else {
                            matches = self.offset == target.len() && self.offset == candidate.len();
                        }
                    }
                }
                if !advance { return Ok(0); }
                let demand = RetirementDemand { copy_bytes: 64, depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                self.offset = 0;
                if matches {
                    self.row_pointer = node.expect("matching layer remains borrowed") as *const RasterLayerNode as usize;
                    self.phase = 3;
                    cx.consume_fuel(1);
                } else if locator.step_where(doc.snapshot, |_| false, cx).map_err(ValueError::invariant)? {
                    self.phase = 5;
                }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                return Ok(u8::from(self.phase == 5));
            }
            let (candidate, asset) = doc.snapshot.assets.entry_at(self.found).ok_or_else(|| ValueError::invariant("Raster preview map index disappeared"))?;
            let work = candidate.len() as u64 + 33;
            if cx.fuel_remaining() <= work { return Ok(0); }
            cx.consume_fuel(work);
            let Some(image) = semio_s_artifact_raster_raster_model::raster_asset_image_ref(asset) else { return Ok(2) };
            let Some(source) = session.read_uri(candidate, operation.generation.0, &operation.canonical_base_revision, incarnation, image) else { return Ok(2) };
            if self.phase == 5 { return Ok(1); }
            if self.phase == 3 {
                let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<TextCopy>>(), depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(0); }
                self.copy = Some(TextCopy(UiTextOriginalCopy::new(source)));
                self.copied = 0;
                self.text_length = source.len();
                self.phase = 4;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                return Ok(0);
            }
            let final_step = self.copied >= source.len();
            let header = if final_step { std::mem::size_of::<Option<UiText>>() + std::mem::size_of::<Option<TextCopy>>() } else { std::mem::size_of::<usize>() };
            let grant = cx.retained_grant();
            if grant.maximum_copy_bytes < header || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(0); }
            let loan = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - header, ..grant };
            let (text, mut progress) = self.copy.as_mut().expect("text cursor was admitted").0.step(source, loan)?;
            if text.is_none() && progress == RetainedCloneProgress::default() { return Ok(0); }
            self.copied += progress.copied_bytes;
            if let Some(text) = text { self.text = Some(text); self.copy = None; self.phase = 5; self.valid = true; }
            progress.copied_items = 1;
            progress.copied_bytes += header;
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            Ok(u8::from(self.phase == 5))
        })?;
        match access {
            PublishedAccess::Applied(1) => Ok(true),
            PublishedAccess::Applied(2) | PublishedAccess::Missing | PublishedAccess::Closing => self.finish_without_text(cx),
            _ => Ok(false),
        }
    }

    /// 🗝️ Borrows the selected snapshot asset index after the retained read finishes.
    pub fn asset_index(&self) -> Option<usize> { (self.phase == 5 && self.valid && self.text.is_some()).then_some(self.found) }

    /// 📍️ Returns the matching node address in the retained immutable snapshot.
    pub fn row_pointer(&self) -> Option<usize> { self.asset_index().map(|_| self.row_pointer) }

    /// ♻️ Returns a paid text owner when its row is outside the visible window.
    pub fn restore_text(&mut self, text: UiText) { self.text = Some(text); }

    /// 📤️ Transfers only the already-paid text when the caller can admit its fixed owner.
    pub fn take_text(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> Option<(UiText, RetainedCloneProgress)> {
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<UiText>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(grant, demand) { return None; }
        self.text.take().map(|text| (text, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}


#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "📥️local/🦀️.rs"]
mod local;
