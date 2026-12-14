//! 🖼️ Supplies a Layout export with the mounted operation's exact paged Original.
use super::{asset, invalid, sum, LayoutExportJob, LayoutExportKind, LayoutOriginalExportWork, ParentSource, WorkInput};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetirementDemand, ValueError, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{DocumentOriginalPagedRead, DocumentOriginalReadAuthority};
use std::mem::size_of;

const MAXIMUM_SOURCE_BYTES: usize = 64 * 1024 * 1024;
type Reader = DocumentOriginalPagedRead<MAXIMUM_SOURCE_BYTES>;
type Pages = ControlledRetirement<PagedBytes<MAXIMUM_SOURCE_BYTES>>;

pub(super) struct OriginalImage {
    index: usize,
    reader: Reader,
    pages: Option<Pages>,
    jpeg: Option<bool>,
}

impl OriginalImage {
    fn paged_jpeg(pages:&Pages)->Result<bool,ValueError>{
        let source=pages.original().ok_or_else(||invalid("export Original pages are absent"))?;
        let mut signature=[0;8];let count=source.read_bytes(0,&mut signature);
        if count>=8&&signature==[137,80,78,71,13,10,26,10]{Ok(false)}else if count>=3&&signature[..3]==[255,216,255]{Ok(true)}else{Err(invalid("export Original image signature is unsupported"))}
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
        sum(Reader::begin_demand(), Self::move_demand::<(usize,Option<bool>)>())
    }

    pub(super) fn begin(index: usize, parent: &ParentSource, input: &WorkInput<'_>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        const HASH_WORK: u64 = 32;
        let demand = Self::birth_demand()?;
        if !LayoutOriginalExportWork::enter(cx, demand, 3) || cx.fuel_remaining() < HASH_WORK + 3 { return Ok(None); }
        let authority = Self::authority(input)?;
        cx.consume_fuel(HASH_WORK);
        let source = asset::picker_original(parent, input.snapshot, input.operation, index)?;
        let Some(reader) = Reader::begin(authority, source.link, source.hash, cx)? else { return Ok(None) };
        LayoutOriginalExportWork::consume(cx, Self::move_demand::<(usize,Option<bool>)>(), 0)?;
        Ok(Some(Self { index, reader, pages: None, jpeg: None }))
    }

    pub(super) fn demand(&self, index: usize, kind: LayoutExportKind, parent: &ParentSource, input: &WorkInput<'_>, export: &LayoutExportJob, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.index != index { return Err(invalid("export Original link changed during collection")); }
        if self.pages.is_some() {
            return if kind == LayoutExportKind::Svg { export.original_paged_svg_admission_demand() } else if let Some(jpeg) = self.jpeg { if jpeg { export.original_paged_jpeg_admission_demand() } else { export.original_paged_png_admission_demand() } } else { Ok(Self::move_demand::<Option<bool>>()) };
        }
        if self.reader.is_ready() { return sum(Reader::take_demand(), Self::move_demand::<Option<Pages>>()); }
        self.reader.demand(Self::authority(input)?, self.link(parent, input)?, body)
    }

    pub(super) fn advance(&mut self, kind: LayoutExportKind, parent: &ParentSource, input: &WorkInput<'_>, export: &mut LayoutExportJob, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(pages) = self.pages.as_mut() {
            if kind == LayoutExportKind::Svg { export.admit_original_paged_svg(self.index, pages, cx)?; }
            else if let Some(jpeg) = self.jpeg { if jpeg { export.admit_original_paged_jpeg(self.index, pages, cx)?; } else { export.admit_original_paged_png(self.index, pages, cx)?; } }
            else { let demand=Self::move_demand::<Option<bool>>();if !LayoutOriginalExportWork::enter(cx,demand,1)||cx.fuel_remaining()<9{return Ok(());}cx.consume_fuel(8);let jpeg=Self::paged_jpeg(pages)?;LayoutOriginalExportWork::consume(cx,demand,0)?;self.jpeg=Some(jpeg); }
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
