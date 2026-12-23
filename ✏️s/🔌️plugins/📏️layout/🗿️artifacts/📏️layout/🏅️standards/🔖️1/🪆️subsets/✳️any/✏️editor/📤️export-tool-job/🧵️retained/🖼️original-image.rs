//! 🖼️ Supplies a Layout export with the mounted operation's exact paged Original.
use super::{asset, invalid, sum, LayoutExportJob, LayoutExportKind, LayoutOriginalExportWork, ParentSource, WorkInput};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetirementDemand, ValueError, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{DocumentOriginalPagedRead, DocumentOriginalReadAuthority};
use semio_s_artifact_layout_layout_engine_export::PagedRasterFormat;
use std::mem::size_of;

const SIGNATURE_BYTES: usize = 12;
const MAXIMUM_SOURCE_BYTES: usize = 64 * 1024 * 1024;
type Reader = DocumentOriginalPagedRead<MAXIMUM_SOURCE_BYTES>;
type Pages = ControlledRetirement<PagedBytes<MAXIMUM_SOURCE_BYTES>>;

pub(super) struct OriginalImage {
    index: usize,
    reader: Reader,
    pages: Option<Pages>,
    format: Option<PagedRasterFormat>,
    card: bool,
    releasing: bool,
}

impl OriginalImage {
    fn paged_format(pages:&Pages)->Result<PagedRasterFormat,ValueError>{
        let source=pages.original().ok_or_else(||invalid("export Original pages are absent"))?;
        let mut signature=[0;SIGNATURE_BYTES];let count=source.read_bytes(0,&mut signature);
        PagedRasterFormat::from_signature(&signature[..count]).ok_or_else(||invalid("export Original image signature is unsupported"))
    }
    fn format_demand(pages: &Pages) -> Result<RetirementDemand, ValueError> {
        let source = pages.original().filter(|source| !source.is_empty()).ok_or_else(|| invalid("export Original pages are absent"))?;
        let length = source.len().min(SIGNATURE_BYTES);
        let mut demand = Self::move_demand::<Option<PagedRasterFormat>>();
        demand.copy_bytes += length;
        demand.depth = source.byte_read_depth(0)?.max(source.byte_read_depth(length - 1)?);
        Ok(demand)
    }
    fn authority<'a>(input: &WorkInput<'a>) -> Result<&'a DocumentOriginalReadAuthority, ValueError> {
        input.context.and_then(|context| context.document_original_read(input.operation))
            .ok_or_else(|| invalid("export Original read authority is absent"))
    }

    fn link<'a>(&self, parent: &'a ParentSource, input: &WorkInput<'_>) -> Result<&'a str, ValueError> {
        asset::current_link(parent, input.snapshot, input.operation, self.index)?
            .map(|link| link.id.as_str())
            .ok_or_else(|| invalid("export Original link is absent"))
    }

    pub(super) fn birth_demand() -> Result<RetirementDemand, ValueError> {
        sum(Reader::begin_demand(), Self::move_demand::<(usize,Option<PagedRasterFormat>)>())
    }

    pub(super) fn begin(index: usize, card: bool, parent: &ParentSource, input: &WorkInput<'_>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        const HASH_WORK: u64 = 32;
        let demand = Self::birth_demand()?;
        if !LayoutOriginalExportWork::enter(cx, demand, 3) || cx.fuel_remaining() < HASH_WORK + 3 { return Ok(None); }
        let authority = Self::authority(input)?;
        cx.consume_fuel(HASH_WORK);
        let source = if card {
            asset::qualified_original_address(asset::current_link(parent, input.snapshot, input.operation, index)?.ok_or_else(|| invalid("export Original link is absent"))?)?
        } else {
            asset::picker_original(parent, input.snapshot, input.operation, index)?
        };
        let Some(reader) = Reader::begin(authority, source.link, source.hash, cx)? else { return Ok(None) };
        LayoutOriginalExportWork::consume(cx, Self::move_demand::<(usize,Option<PagedRasterFormat>)>(), 0)?;
        Ok(Some(Self { index, reader, pages: None, format: None, card, releasing: false }))
    }

    pub(super) fn demand(&self, index: usize, kind: LayoutExportKind, parent: &ParentSource, input: &WorkInput<'_>, export: &LayoutExportJob, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.index != index { return Err(invalid("export Original link changed during collection")); }
        if let Some(pages) = self.pages.as_ref() {
            if self.card { return export.card_original_demand(pages, body); }
            return if kind == LayoutExportKind::Svg { export.original_paged_svg_admission_demand(pages) } else if let Some(format) = self.format { export.original_paged_raster_admission_demand(format, pages) } else { Self::format_demand(pages) };
        }
        if self.reader.is_ready() { return sum(Reader::take_demand(), Self::move_demand::<Option<Pages>>()); }
        self.reader.demand(Self::authority(input)?, self.link(parent, input)?, body)
    }

    pub(super) fn advance(&mut self, kind: LayoutExportKind, parent: &ParentSource, input: &WorkInput<'_>, export: &mut LayoutExportJob, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(pages) = self.pages.as_mut() {
            if self.card { self.releasing = export.admit_original_card_asset(self.index, pages, cx)?; }
            else if kind == LayoutExportKind::Svg { export.admit_original_paged_svg(self.index, pages, cx)?; }
            else if let Some(format) = self.format { export.admit_original_paged_raster(self.index, format, pages, cx)?; }
            else { let demand=Self::format_demand(pages)?;
                if !LayoutOriginalExportWork::enter(cx,demand,1)||cx.fuel_remaining()<(SIGNATURE_BYTES as u64 + 1){return Ok(());}
                cx.consume_fuel(SIGNATURE_BYTES as u64);
                LayoutOriginalExportWork::consume(cx,demand,0)?;
                self.format=Some(Self::paged_format(pages)?); }
        } else if self.reader.is_ready() {
            if cx.fuel_remaining() < 2 { return Ok(()); }
            if let Some(source) = self.reader.take(cx)? {
                LayoutOriginalExportWork::consume(cx, Self::move_demand::<Option<Pages>>(), 0)?;
                self.pages = Some(source);
            }
        } else {
            let link = self.link(parent, input)?;
            self.reader.advance(Self::authority(input)?, link, cx)?;
        }
        Ok(())
    }

    /// ♻️ Marks the source as spent; its owner retires it before the export goes on.
    pub(super) fn release(&mut self) {
        self.releasing = true;
    }

    pub(super) fn is_releasing(&self) -> bool {
        self.releasing && !self.terminal_is_empty()
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.reader.terminal_is_empty() { return self.reader.close_demand(body); }
        self.pages.as_ref().map_or_else(|| Ok(Default::default()), |pages| pages.next_demand(body))
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.reader.terminal_is_empty() { self.reader.close_step(cx)?; return Ok(()); }
        if let Some(pages) = self.pages.as_mut().filter(|pages| !pages.terminal_is_empty()) {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = pages.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| pages.step(body, effect))?;
        }
        Ok(())
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.reader.terminal_is_empty() && self.pages.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
    }

    fn move_demand<T>() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<T>(), depth: 1, ..Default::default() }
    }
}
