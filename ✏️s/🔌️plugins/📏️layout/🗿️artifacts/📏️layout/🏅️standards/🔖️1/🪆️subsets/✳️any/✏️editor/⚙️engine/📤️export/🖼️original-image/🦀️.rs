//! 🖼️ Retains the exact image supplied by the Layout document’s original export owner.
use super::*;
use semio_framework_job::OriginalTurnFailure;
use semio_framework_2d_text_font::work::RetainedWorkLedger;
use semio_framework_pixels::image_decoding::{ImageDecodeError, PagedImageDecodeJob, PagedImageLimits};
use semio_framework_value::{ByteReadSource, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use semio_s_artifact_layout_layout_model::ImageLink;
use std::mem::size_of;

type OriginalPages = PagedBytes<{64 * 1024 * 1024}>;
type OriginalDonor = ControlledRetirement<OriginalPages>;
const MIME_SIGNATURE_BYTES: usize = 12;
const SVG_SOURCE_BYTES_PER_TURN: usize = 15;

/// 🧮️ The largest card asset original an export reads. One asset is held at a time: its pages, the copy the card job
/// opens with and the job's own buffer stay below three times this bound.
pub const MAX_LAYOUT_EXPORT_ORIGINAL_ASSET_BYTES: usize = 64 << 20;
const CARD_SOURCE_BYTES_PER_TURN: usize = 65_536;

#[derive(Clone, Copy)]
enum SvgImageMime { Png, Jpeg, Gif, WebP }
semio_framework_value::artifact_retire_leaf!(SvgImageMime);

impl SvgImageMime {
    fn from_signature(signature: &[u8]) -> Option<Self> {
        if signature.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]) { return Some(Self::Png); }
        if signature.starts_with(&[255, 216, 255]) { return Some(Self::Jpeg); }
        if signature.starts_with(b"GIF87a") || signature.starts_with(b"GIF89a") { return Some(Self::Gif); }
        if signature.starts_with(b"RIFF") && signature.get(8..12) == Some(b"WEBP") { return Some(Self::WebP); }
        None
    }

    fn data_prefix(self) -> &'static [u8] {
        match self {
            Self::Png => b"data:image/png;base64,",
            Self::Jpeg => b"data:image/jpeg;base64,",
            Self::Gif => b"data:image/gif;base64,",
            Self::WebP => b"data:image/webp;base64,",
        }
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct PagedSvgImage {
    bytes: OriginalPages,
    mime: SvgImageMime,
}

impl PagedSvgImage {
    pub(super) fn emission_fuel(&self, offset: usize) -> u64 {
        let count = (self.bytes.len() - offset).min(SVG_SOURCE_BYTES_PER_TURN);
        (count + count.div_ceil(3) * 4) as u64
    }

    pub(super) fn read_depth(&self, phase: u8, offset: usize) -> Result<usize, ValueError> {
        if phase != 2 || offset == self.bytes.len() { return Ok(1); }
        let last = (offset + SVG_SOURCE_BYTES_PER_TURN).min(self.bytes.len()) - 1;
        read_depth(&self.bytes, offset, last)
    }

    pub(super) fn emit_one(&self, phase: &mut u8, offset: &mut usize, output: &mut ChunkRope, work: &mut OutputWork) -> Result<bool, String> {
        if *phase == 1 {
            output.append(self.mime.data_prefix(), work)?;
            *phase = 2;
            return Ok(false);
        }
        let count = (self.bytes.len() - *offset).min(SVG_SOURCE_BYTES_PER_TURN);
        if count == 0 { return Ok(true); }
        let depth = self.read_depth(*phase, *offset).map_err(|error| error.to_string())?;
        let mut bytes = [0; SVG_SOURCE_BYTES_PER_TURN];
        work.copy(count, depth)?;
        if self.bytes.read_bytes(*offset, &mut bytes[..count]) != count {
            return Err("layout-export-original-svg-range".into());
        }
        let mut encoded = [0; SVG_SOURCE_BYTES_PER_TURN.div_ceil(3) * 4];
        let length = count.div_ceil(3) * 4;
        work.copy(length, 1)?;
        super::advance_commit_and_codec::write_base64(&bytes[..count], &mut encoded[..length]);
        output.append(&encoded[..length], work)?;
        *offset += count;
        Ok(false)
    }
}

fn read_depth(bytes: &OriginalPages, first: usize, last: usize) -> Result<usize, ValueError> {
    Ok(bytes.byte_read_depth(first)?.max(bytes.byte_read_depth(last)?))
}

impl LayoutExportJob {
    /// 🔐️ Enables qualified Original reads for the retained document export command.
    pub fn with_original_images(mut self) -> Self {
        self.original_images = true;
        self
    }

    pub(super) fn requires_original_image(&self, link: &ImageLink) -> bool {
        self.original_images && link.state.as_deref() == Some("ready")
            && link.proxy_data_url.as_deref().is_none_or(str::is_empty)
            && link.artifact_kind.is_empty() && link.artifact_ref.is_empty()
    }

    /// 🧭 Returns the active plan item’s snapshot link address to the owning export command.
    pub fn required_original_image(&self) -> Option<usize> {
        if self.closing || !self.original_images { return None; }
        if let Some(index) = self.cards.wanted_original() { return Some(index); }
        if self.stage != ExportStage::Encode { return None; }
        let state = self.fidelity.as_ref()?;
        if state.prepared || state.owners.pending_svg.is_some() || state.owners.pending_raster.is_some() || state.original_decoder.is_some() { return None; }
        let PdfItem::Image { link: Some(index), proxy: None, placeholder: false, raster: None, .. } = self.pdf_items.get(state.item)? else { return None; };
        let link = self.request.as_ref()?.snapshot.links.get(*index)?;
        self.requires_original_image(link).then_some(*index)
    }

    /// 📏 Quotes the signature read and custody transfer into the active SVG paint plan.
    pub fn original_paged_svg_admission_demand(&self, donor: &OriginalDonor) -> Result<RetirementDemand, ValueError> {
        let bytes = donor.original().filter(|bytes| !bytes.is_empty()).ok_or_else(|| ValueError::invariant("SVG original donor has no readable bytes"))?;
        let count = bytes.len().min(MIME_SIGNATURE_BYTES);
        Ok(RetirementDemand {
            copy_bytes: count + size_of::<Option<PagedSvgImage>>(),
            depth: read_depth(bytes, 0, count - 1)?,
            ..Default::default()
        })
    }

    /// 🃏️ Whether the link the export waits for is the original asset of a card.
    pub fn wants_card_original(&self, index: usize) -> bool {
        !self.closing && self.cards.wanted_original() == Some(index)
    }

    /// 📏️ Quotes the next chunk of a card original under the caller's copy grant.
    pub fn card_original_demand(&self, donor: &OriginalDonor, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        let bytes = donor.original().filter(|bytes| !bytes.is_empty()).ok_or_else(|| ValueError::invariant("Card original donor has no readable bytes"))?;
        if bytes.len() > MAX_LAYOUT_EXPORT_ORIGINAL_ASSET_BYTES {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Card original exceeds the export asset bound"));
        }
        let offset = self.cards.original_length();
        let count = bytes.len().saturating_sub(offset).min(CARD_SOURCE_BYTES_PER_TURN).min(maximum_copy_bytes);
        let depth = if count == 0 { 1 } else { read_depth(bytes, offset, offset + count - 1)? };
        Ok(RetirementDemand { copy_bytes: count, depth, ..Default::default() })
    }

    /// 📥️ Copies one chunk of a card original into its card; `true` once the donor may be retired.
    pub fn admit_original_card_asset(&mut self, index: usize, donor: &OriginalDonor, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if (cx.operation(), cx.generation()) != self.source_identity || !self.wants_card_original(index) {
            return Err(ValueError::invariant("Layout card original owner or active link changed").into());
        }
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(false); }
        let demand = self.card_original_demand(donor, cx.retained_grant().maximum_copy_bytes)?;
        if demand.copy_bytes == 0 || !cx.admit_work_step(demand)? { return Ok(false); }
        let bytes = donor.original().ok_or_else(|| ValueError::invariant("Card original donor disappeared"))?;
        let done = self.cards.copy_original(bytes.len(), demand.copy_bytes, |offset, target| bytes.read_bytes(offset, target)).map_err(ValueError::invariant)?;
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        Ok(done)
    }

    /// 🩹️ Gives up on the original of the card waiting for link `index`; it is drawn from its preview asset.
    pub fn reject_original_card_asset(&mut self, index: usize) {
        if self.wants_card_original(index) { self.cards.reject_original(); }
    }

    /// 📋️ What this export changes or loses, as diagnostic code and the link or frame concerned.
    pub fn losses(&self) -> Vec<(String, String)> {
        let Some(request) = self.request.as_ref() else { return Vec::new() };
        let linked = |id: &str| request.snapshot.links.iter().find(|link| link.id == id);
        let named = |id: &str| linked(id).filter(|link| !link.path.is_empty()).map_or_else(|| id.to_owned(), |link| link.path.clone());
        let painted = matches!(request.kind, LayoutExportKind::Png | LayoutExportKind::Svg | LayoutExportKind::Pdf);
        semio_s_artifact_layout_layout_io::interchange::export_losses(&request.snapshot, request.kind.extension())
            .into_iter()
            .map(|loss| (loss.code, loss.subject.unwrap_or_default()))
            .filter(|(code, id)| !(painted && code == "layout.export.image-placeholder" && linked(id).is_some_and(|link| self.requires_original_image(link))))
            .filter(|(_, id)| self.concerns_selection(id))
            .chain(self.original_fallbacks().iter().map(|id| ("layout.export.original-unavailable".to_owned(), id.clone())))
            .chain(self.pdf_items.iter().filter_map(|item| match item {
                PdfItem::Image { raster: Some(raster), link, mark, .. } if raster.reduced => Some(("layout.export.image-downscaled".to_owned(), link.and_then(|index| request.snapshot.links.get(index)).map_or_else(|| mark.clone(), |link| link.id.clone()))),
                PdfItem::Image { link, mark, placeholder: true, .. } if mark == faithful_primitives::UNREADABLE_IMAGE => Some(("layout.export.image-unreadable".to_owned(), link.and_then(|index| request.snapshot.links.get(index)).map_or_else(String::new, |link| link.id.clone()))),
                _ => None,
            }))
            .chain(self.omitted_pages().then(|| ("layout.export.other-pages-omitted".to_owned(), request.page_id.clone().unwrap_or_default())))
            .map(|(code, id)| (code, named(&id)))
            .collect()
    }

    /// 💬️ What the refused card frame `id` says about why, in English and German.
    pub fn card_issue(&self, id: &str) -> Option<(String, String)> {
        let issue = semio_s_artifact_layout_layout_io::card_scene::card_issue(&self.request.as_ref()?.snapshot, id)?;
        Some((issue.en, issue.de))
    }

    /// 📄️ Whether the format holds one page of a document that has more.
    fn omitted_pages(&self) -> bool {
        self.request.as_ref().is_some_and(|request| matches!(request.kind, LayoutExportKind::Png | LayoutExportKind::Svg | LayoutExportKind::Step) && self.selection().count() < request.snapshot.pages.len())
    }

    /// 🩹️ Notes that the package holds only the preview of link `id` because its stored original is unavailable.
    pub fn reject_original_package_link(&mut self, id: &str) {
        self.cards.fell_back(id.to_owned());
    }

    /// ⚠️ The links whose cards were exported from the preview asset because the original was unavailable.
    pub fn original_fallbacks(&self) -> &[String] {
        self.cards.fallbacks()
    }

    fn admit_image_owner(&self, index: usize, kind: LayoutExportKind, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if (cx.operation(), cx.generation()) != self.source_identity || self.required_original_image() != Some(index)
            || self.request.as_ref().is_none_or(|request| request.kind != kind) {
            return Err(ValueError::invariant("Layout original image owner or active link changed"));
        }
        Ok(())
    }

    /// 🧳 Transfers the admitted octets to SVG paint without decoding or duplicating the source.
    pub fn admit_original_paged_svg(&mut self, index: usize, donor: &mut OriginalDonor, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.admit_image_owner(index, LayoutExportKind::Svg, cx)?;
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < MIME_SIGNATURE_BYTES as u64 + 1 { return Ok(false); }
        let demand = self.original_paged_svg_admission_demand(donor)?;
        if !cx.admit_work_step(demand)? { return Ok(false); }
        let mut signature = [0; MIME_SIGNATURE_BYTES];
        let bytes = donor.original().ok_or_else(|| ValueError::invariant("SVG original image donor disappeared"))?;
        let count = bytes.read_bytes(0, &mut signature);
        cx.consume_fuel(count as u64 + 1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })?;
        let mime = SvgImageMime::from_signature(&signature[..count])
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "SVG original image signature is unsupported"))?;
        let fidelity = self.fidelity.as_mut().ok_or_else(|| ValueError::invariant("SVG paint plan is absent"))?;
        cx.consume_retained(RetainedCloneProgress { copied_bytes: size_of::<Option<PagedSvgImage>>(), ..Default::default() })?;
        let bytes = donor.take_original().ok_or_else(|| ValueError::invariant("SVG original image donor is retiring"))?;
        fidelity.owners.pending_svg = Some(PagedSvgImage { bytes, mime });
        Ok(true)
    }
}

impl LayoutExportJob {
    /// 📐️ Quotes the selected frame decoder and original source handoff.
    pub fn original_paged_raster_admission_demand(&self, format: PagedRasterFormat, donor: &OriginalDonor) -> Result<RetirementDemand, ValueError> {
        let source = donor.original().ok_or_else(|| ValueError::invariant("Layout original raster donor has no readable bytes"))?;
        let mut demand = PagedImageDecodeJob::source_birth_demand(source, format).map_err(raster_fault)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<PagedImageDecodeJob>>())
            .ok_or_else(|| ValueError::invariant("Layout original raster admission quote overflow"))?;
        Ok(demand)
    }

    /// 📥 Admits the exact active PNG or PDF image into its bounded original decoder.
    pub fn admit_original_paged_raster(&mut self, index: usize, format: PagedRasterFormat, donor: &mut OriginalDonor, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let kind = self.request.as_ref().map(|request| request.kind)
            .filter(|kind| matches!(kind, LayoutExportKind::Png | LayoutExportKind::Pdf))
            .ok_or_else(|| ValueError::invariant("Layout original raster requires a PNG or PDF request"))?;
        self.admit_image_owner(index, kind, cx)?;
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let demand = self.original_paged_raster_admission_demand(format, donor)?;
        if !cx.admit_work_step(demand)? { return Ok(false); }
        let fidelity = self.fidelity.as_mut().ok_or_else(|| ValueError::invariant("Layout original raster paint plan is absent"))?;
        let limits = PagedImageLimits {
            max_bytes: MAX_LAYOUT_EXPORT_IMAGE_PIXELS as usize * 4,
            max_pixels: MAX_LAYOUT_EXPORT_IMAGE_PIXELS as usize,
            max_chunks: 65_536,
            max_working_bytes: MAX_LAYOUT_EXPORT_IMAGE_PIXELS as usize * 4,
        };
        let grant = semio_framework_value::RetainedCloneGrant {
            maximum_copy_bytes: cx.retained_grant().maximum_copy_bytes - size_of::<Option<PagedImageDecodeJob>>(),
            ..cx.retained_grant()
        };
        let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| PagedImageDecodeJob::admit(donor, format, limits, effect))? else { return Ok(false); };
        cx.consume_work(performed);
        let Some((decoder, mut receipt)) = result.map_err(raster_fault)? else { return Ok(false); };
        fidelity.owners.pending_raster = Some(decoder);
        receipt.copied_bytes += size_of::<Option<PagedImageDecodeJob>>();
        cx.consume_retained(receipt)?;
        Ok(true)
    }
}

fn raster_fault(error: ImageDecodeError) -> ValueError {
    let kind = match error {
        ImageDecodeError::Invalid(_) | ImageDecodeError::UnsupportedMime => ValueRefusalKind::InvalidValue,
        ImageDecodeError::Incomplete => ValueRefusalKind::InvariantViolated,
        ImageDecodeError::Cancelled => ValueRefusalKind::Canceled,
        ImageDecodeError::WorkLimit => ValueRefusalKind::WorkLimit,
        ImageDecodeError::AllocationFailed => ValueRefusalKind::AllocationFailed,
    };
    ValueError::new(kind, error.to_string())
}

impl FidelityState {
    pub(super) fn paged_raster_demand(&self, items: &PlanItems) -> Result<Option<RetirementDemand>, ValueError> {
        if !matches!(items.get(self.item), Some(PdfItem::Image { raster: None, placeholder: false, .. })) { return Ok(None); }
        if self.owners.pending_raster.is_some() {
            return RetainedWorkLedger::slot_demand(&self.owners.original_decoders).map(Some).map_err(ValueError::invariant);
        }
        let Some(index) = self.original_decoder else { return Ok(None); };
        let decoder = self.owners.original_decoders.get(index)
            .ok_or_else(|| ValueError::invariant("Layout original image decoder is absent"))?;
        if decoder.is_ready() { return Ok(Some(raster_handoff_demand())); }
        decoder.demand().map(Some).map_err(raster_fault)
    }

    pub(super) fn advance_paged_raster(&mut self, raster: &mut Option<PdfRaster>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.owners.pending_raster.is_some() {
            let list = &mut self.owners.original_decoders;
            let demand = RetainedWorkLedger::slot_demand(list).map_err(ValueError::invariant)?;
            if !cx.admit_work_step(demand)? { return Ok(()); }
            let grant = cx.retained_grant();
            let mut work = RetainedWorkLedger::new(grant);
            let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| -> Result<(), ValueError> {
                if !work.slot(list, effect)? { return Ok(()); }
                let index = list.len();
                let decoder = self.owners.pending_raster.take().ok_or_else(|| ValueError::invariant("Layout original image admission was lost"))?;
                if let Err((error, decoder)) = work.push(list, decoder) {
                    self.owners.pending_raster = Some(decoder);
                    return Err(ValueError::invariant(error));
                }
                self.original_decoder = Some(index);
                Ok(())
            })? else { return Ok(()); };
            cx.consume_work(performed);
            cx.consume_retained(work.receipt())?;
            return Ok(result?);
        }

        let index = self.original_decoder.ok_or_else(|| ValueError::invariant("Layout original image decoder address is absent"))?;
        let decoder = self.owners.original_decoders.get_mut(index)
            .ok_or_else(|| ValueError::invariant("Layout original image decoder is absent"))?;
        let ready = decoder.is_ready();
        let demand = if ready { raster_handoff_demand() } else { decoder.demand().map_err(raster_fault)? };
        let fuel = if ready { 1 } else { decoder.work_demand().map_err(raster_fault)? };
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < fuel || !cx.admit_work_step(demand)? { return Ok(()); }
        let mut grant = cx.retained_grant();
        if ready { grant.maximum_copy_bytes -= size_of::<Option<PdfRaster>>(); }
        let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
            if ready {
                let Some((image, mut receipt)) = decoder.take_paged_result(effect).map_err(raster_fault)? else { return Ok(RetainedCloneProgress::default()); };
                *raster = Some(PdfRaster { reduced: false, width: image.width, height: image.height, resource: None, rgba: RasterStorage::Paged(image) });
                receipt.copied_bytes += size_of::<Option<PdfRaster>>();
                return Ok(receipt);
            }
            decoder.advance(effect).map(|(_, receipt)| receipt).map_err(raster_fault)
        })? else { return Ok(()); };
        cx.consume_work(performed);
        let receipt = result.as_ref().map_or_else(|_| if ready { RetainedCloneProgress::default() } else { decoder.last_turn_progress() }, |receipt| *receipt);
        cx.consume_retained(receipt)?;
        result?;
        Ok(())
    }
}

fn raster_handoff_demand() -> RetirementDemand {
    RetirementDemand {
        copy_bytes: size_of::<Option<semio_framework_pixels::PagedRaster>>() + size_of::<Option<PdfRaster>>(),
        depth: 1,
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
