//! 📤️ Original export custody covers banded composition, streamed file rows, bounded base64 pages and funded close.
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_io::RasterCompositeWork;
use semio_s_artifact_raster_raster_io_formats::{RasterPsdRawStream, RASTER_PSD_RECORD_BUFFER_BYTES};
use semio_framework_pixels_export::{ImageExportFormat,ImageRowEncoder};
use semio_framework_pixels_export_scale::{ScaleRequest,ScaledBands};
#[path="📏️scale/🦀️.rs"]
mod scale;
use semio_plugin::app::ArtifactOutputChunks;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementOutcome, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkPoll, ValueError,ValueRefusalKind,RetirementDemand,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,retained_clone::{RetainedCloneClose,retained_clone_grant_admits}, RetirementPollExit};
#[path = "🥞️composite/🦀️.rs"]
mod photoshop_composite;
use photoshop_composite::PhotoshopCompositePages;
use std::mem::{ManuallyDrop,size_of};
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct ExportData{pending:Vec<u8>,page:Option<Vec<u8>>,held:Vec<u8>,scaled:Vec<u8>,merged:Vec<Vec<u8>>}
pub struct ImageExportWork{transparent:bool,document_kind:Option<DocumentExport>,raw_photoshop:bool,photoshop:Option<RasterPsdRawStream>,photoshop_composite:Option<PhotoshopCompositePages>,source:Vec<u8>,offset:usize,composite:ManuallyDrop<Option<RasterCompositeWork>>,format:ImageExportFormat,encoder:Option<ImageRowEncoder>,data:ManuallyDrop<Option<ExportData>>,retirement:RetainedCloneClose,phase:u8,emitted:usize,document:usize,pub done:bool,pub closing:bool,failed:bool,request:ScaleRequest,scale:Option<ScaledBands>}
impl Default for ImageExportWork{fn default()->Self{Self{transparent:false,document_kind:None,raw_photoshop:false,photoshop:None,photoshop_composite:None,source:Vec::new(),offset:0,composite:ManuallyDrop::new(None),format:ImageExportFormat::Png,encoder:None,data:ManuallyDrop::new(Some(ExportData{pending:Vec::new(),page:None,held:Vec::new(),scaled:Vec::new(),merged:Vec::new()})),retirement:Default::default(),phase:0,emitted:0,document:0,done:false,closing:false,failed:false,request:Default::default(),scale:None}}}
/// 🗂️ The exports a stdio leaf writes as a whole file, unlike the row-encoded pixel formats.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DocumentExport{Svg,Pdf,Json,Psd}
impl DocumentExport{
 /// 📄️ Download name and media type.
 pub fn file(self)->(&'static str,&'static str){match self{Self::Svg=>("image.svg","image/svg+xml"),Self::Pdf=>("image.pdf","application/pdf"),Self::Json=>("image.json","application/json"),Self::Psd=>("image.psd","image/vnd.adobe.photoshop")}}
 fn write(self,document:&RasterSnapshot)->Result<Option<Vec<u8>>,ValueError>{
  use semio_s_artifact_raster_raster_io_formats::export::serializers::artifacts;
  match self{Self::Psd=>return Err(fault("raster.export-phase")),Self::Svg=>artifacts::svg::v1_1::any::serialize_bytes(document).map(Some),Self::Pdf=>artifacts::pdf::v1_7::any::serialize_bytes(document).map(Some),Self::Json=>artifacts::json::v_rfc8259::any::serialize_bytes_bounded(document,semio_s_artifact_raster_raster_editor_commands_2::commands::import_png::MAX_FILE_BYTES as usize)}.map_err(|_|fault(if self==Self::Json{"raster.asset-owner-unavailable"}else{"raster.export-no-visible-pixels"}))
 }
}
fn json_export_too_large(kind: DocumentExport, bytes: usize) -> bool {
    kind == DocumentExport::Json && bytes > semio_s_artifact_raster_raster_editor_commands_2::commands::import_png::MAX_FILE_BYTES as usize
}
fn fault(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
/// 📐️ Bytes that fit one original base64 export page without intermediate padding.
pub const BASE64_INPUT_BYTES: usize = ArtifactOutputChunks::CHUNK_BYTES / 4 * 3;

/// ⏳️ Debits an export turn before its work can touch the original output.
pub fn pay_export_work(effect: &mut RetainedAllocationEffect<'_>, work: u128) -> Result<(), ValueError> {
    let units = u64::try_from(work).map_err(|_| ValueError::literal(ValueRefusalKind::WorkLimit, "raster.export.work-limit"))?;
    if units == 0 || effect.performed(units)? { return Ok(()); }
    Err(ValueError::literal(ValueRefusalKind::WorkLimit, "raster.export.work-limit"))
}
/// 🗜️ Filtered bytes one encode step consumes at most.
const ENCODE_BLOCK_BYTES:usize=4096;
/// 🧱️ Encoded bytes held between the row encoder and the base64 pages.
const PENDING_BYTES:usize=BASE64_INPUT_BYTES+ImageRowEncoder::MAXIMUM_APPEND_BYTES;
/// 🧮️ Source pixels one preparation step copies at most.
const PREPARE_BODY:usize=32768;
/// 📐️ Resampling units one scale step spends at most.
const SCALE_UNITS:u64=1<<14;
pub fn empty_refusal_ready(phase:u8,band_ready:bool,empty:bool)->bool{phase==2&&band_ready&&empty}
impl ImageExportWork{
 pub fn json_refusal_ready(&self)->bool{self.phase==10}
 pub fn empty_refusal_ready(&self)->bool{self.composite.as_ref().as_ref().is_some_and(|composite|empty_refusal_ready(self.phase,composite.band().is_some(),composite.is_empty_stack()))}
 /// 🗂️ Work for an export to `format`.
 pub fn of(format:ImageExportFormat)->Self{let mut work=Self::default();work.format=format;work}
 pub fn format(&self)->ImageExportFormat{self.format}
 /// 🗂️ Work for a whole-file export through a stdio leaf.
 pub fn document(kind: DocumentExport) -> Self {
    let mut work = Self::default();
    work.document_kind = Some(kind);
    work
 }
 /// 💾️ Uses raw bytes for the natural-file segmented delivery path.
 pub fn natural_photoshop() -> Self {
    let mut work = Self::document(DocumentExport::Psd);
    work.raw_photoshop = true;
    work
 }
 pub fn is_natural_photoshop(&self) -> bool { self.raw_photoshop }
 fn page_output(&self) -> usize {
    if self.raw_photoshop { self.page_input() } else { self.page_input().div_ceil(3) * 4 }
 }
 /// 🫥️ Whether a composed pixel is not opaque.
 pub fn transparent(&self)->bool{self.transparent}
 pub fn filename(&self)->&'static str{self.document_kind.map_or_else(||self.format.filename(),|kind|kind.file().0)}
 pub fn mime_type(&self)->&'static str{self.document_kind.map_or_else(||self.format.mime_type(),|kind|kind.file().1)}
 fn encoded(&self)->bool{if let Some(psd)=self.photoshop.as_ref(){psd.done()}else if self.document_kind.is_some(){self.phase>1&&self.offset==self.source.len()}else{self.encoder.as_ref().is_some_and(ImageRowEncoder::done)}}
 pub fn stage(&self)->&'static str{if let Some(psd)=self.photoshop.as_ref(){return psd.stage()}if self.document_kind.is_some(){return match self.phase{0=>"composite",1=>"prepare",_=>"output"}}let encoded=self.encoded();match self.phase{0|1=>"prepare",8|9=>"scale",2 if self.encoder.is_none()=>"composite",2..=6 if !encoded=>self.format.encode_stage(),_=>"output"}}
 pub fn page_ready(&self)->bool{!self.closing&&!self.failed&&self.phase==6}
 fn page_input(&self)->usize{self.data.as_ref().unwrap().pending.len().min(BASE64_INPUT_BYTES)}
 pub fn demands(&self) -> Result<RetirementDemand, ValueError> {
    if self.closing || self.failed || self.done { return Err(fault("raster.export-inactive")); }
    let item = RetirementDemand { depth: 1, ..Default::default() };
    match self.phase {
        1 => Ok(RetirementDemand { capacity_bytes: PENDING_BYTES, ..item }),
        11 => Ok(RetirementDemand { capacity_bytes: RASTER_PSD_RECORD_BUFFER_BYTES, ..item }),
        3 if self.photoshop.as_ref().is_some_and(RasterPsdRawStream::needs_composite) => self.photoshop_composite.as_ref().unwrap().demands(self.composite.as_ref(), &self.data.as_ref().unwrap().merged),
        3 if self.photoshop.is_some() => Ok(RetirementDemand { copy_bytes: 1, ..item }),
        2 if self.composite.as_ref().unwrap().band().is_none() => self.composite.as_ref().unwrap().demands(PREPARE_BODY),
        3 => Ok(RetirementDemand { copy_bytes: ENCODE_BLOCK_BYTES, ..item }),
        4 => Ok(RetirementDemand { capacity_bytes: self.page_output(), ..item }),
        5 => Ok(RetirementDemand { copy_bytes: self.data.as_ref().unwrap().pending.len() + self.page_output(), ..item }),
        6 => Ok(RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), ..item }),
        8 => Ok(RetirementDemand { capacity_bytes: self.scale_buffer_bytes(), ..item }),
        9 => Ok(RetirementDemand { copy_bytes: ENCODE_BLOCK_BYTES, ..item }),
        _ => Ok(item),
    }
 }

 pub fn advance(&mut self, document: &RasterSnapshot, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementOutcome {
    let start = effect.performed_work();
    let result = self.advance_step(document, effect);
    if result.is_err() { self.failed = true; }
    OriginalRetirementOutcome { result, work: effect.performed_work() - start }
 }

 fn advance_step(&mut self, document: &RasterSnapshot, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, OriginalRetirementFailure> {
    let demand = self.demands()?;
    let grant = effect.grant();
    let idle = RetainedCloneStep::Progress(Default::default());
    let remaining = effect.remaining_work_units()?;
    if remaining == 0 || !retained_clone_grant_admits(grant, demand) { return Ok(idle); }
    if self.document != 0 && self.document != document as *const RasterSnapshot as usize {
        return Err(fault("raster.export-source-revision-changed").into());
    }
    let mut progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
    match self.phase {
        0 if self.document_kind == Some(DocumentExport::Psd) => {
            pay_export_work(effect, 1)?;
            let quota = (if self.raw_photoshop { ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES } else { ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES / 4 * 3 }) as u64;
            let open_cap = semio_s_artifact_raster_raster_import_ingress::MAXIMUM_ENCODED_BYTES as u64;
            self.photoshop = Some(RasterPsdRawStream::new(document, quota.min(open_cap))?);
            self.photoshop_composite = Some(PhotoshopCompositePages::new(document.canvas.width, document.canvas.height)?);
            self.document = document as *const RasterSnapshot as usize;
            self.phase = 11;
        }
        11 => {
            pay_export_work(effect, 1)?;
            if effect.actual().is_some() { return Err(fault("raster.export-allocation-marker-occupied").into()); }
            let scratch = &mut self.data.as_mut().unwrap().held;
            *effect.actual() = Some(0);
            scratch.try_reserve_exact(RASTER_PSD_RECORD_BUFFER_BYTES).map_err(|_| fault("raster.export-page-allocation-refused"))?;
            *effect.actual() = Some(scratch.capacity());
            progress.retained_capacity_bytes = scratch.capacity();
            self.phase = 1;
        }
        0 if self.document_kind.is_some() => {
            pay_export_work(effect, 1)?;
            let source = self.document_kind.unwrap().write(document)?;
            let too_large = source.as_ref().is_none_or(|source| json_export_too_large(self.document_kind.unwrap(), source.len()));
            let source = source.unwrap_or_default();
            if !too_large && source.len().div_ceil(3) * 4 > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES { return Err(fault("raster.export.too-large").into()); }
            self.document = document as *const RasterSnapshot as usize;
            self.source = source;
            self.phase = if too_large { 10 } else { 1 };
        }
        0 => {
            pay_export_work(effect, 1)?;
            let composite = RasterCompositeWork::new(document)?.banded();
            self.document = document as *const RasterSnapshot as usize;
            *self.composite = Some(composite);
            self.phase = 1;
        }
        1 | 4 => {
            pay_export_work(effect, 1)?;
            if self.phase == 4 && self.emitted + self.page_output() > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES {
                return Err(fault("raster.export.too-large").into());
            }
            if effect.actual().is_some() { return Err(fault("raster.export-allocation-marker-occupied").into()); }
            let mut buffer = Vec::new();
            *effect.actual() = Some(0);
            buffer.try_reserve_exact(demand.capacity_bytes).map_err(|_| fault("raster.export-page-allocation-refused"))?;
            *effect.actual() = Some(buffer.capacity());
            progress.retained_capacity_bytes = buffer.capacity();
            let data = self.data.as_mut().unwrap();
            if self.phase == 1 { data.pending = buffer; self.phase = if self.document_kind.is_some() { 3 } else { 2 }; } else { data.page = Some(buffer); self.phase = 5; }
        }
        2 => {
            let composite = self.composite.as_mut().unwrap();
            if composite.band().is_none() {
                return composite.advance(document, PREPARE_BODY, effect).result.map_err(Into::into);
            }
            pay_export_work(effect, 1)?;
            if composite.is_empty_stack() { return Err(fault("raster.export-no-visible-pixels").into()); }
            if !self.transparent { self.transparent = composite.band().is_some_and(|(_, _, _, rows)| rows.chunks_exact(4).any(|pixel| pixel[3] != 255)); }
            if self.encoder.is_none() && self.scale.is_none() && self.plan_scale()? { self.phase = 8; } else { self.phase = if self.scale.is_some() { 9 } else { 3 }; }
        }
        3 if self.photoshop.is_some() => {
            let psd = self.photoshop.as_mut().unwrap();
            let data = self.data.as_mut().unwrap();
            let composite = if psd.needs_composite() {
                let spool = self.photoshop_composite.as_mut().unwrap();
                let Some(frame) = spool.frame(&data.merged) else {
                    return spool.advance(document, &mut self.composite, &mut data.merged, effect);
                };
                Some(frame)
            } else { None };
            let offset = data.pending.len();
            let available = if psd.writes_output() { ENCODE_BLOCK_BYTES.min(grant.maximum_copy_bytes).min((remaining / 4) as usize) } else { 0 };
            let end = offset + available.min(data.pending.capacity() - offset);
            data.pending.resize(end, 0);
            let result = psd.advance(document, composite.as_ref(), &mut data.held, &mut data.pending[offset..end], effect).result;
            let written = result.as_ref().ok().and_then(Option::as_ref).map_or(0, |turn| turn.written);
            data.pending.truncate(offset + written);
            if let Some(turn) = result? {
                progress = turn.progress;
                if data.pending.len() >= BASE64_INPUT_BYTES || turn.done { self.phase = 4; }
            } else {
                return Ok(idle);
            }
        }
        3 if self.document_kind.is_some() => {
            let pending = &mut self.data.as_mut().unwrap().pending;
            let count = (BASE64_INPUT_BYTES - pending.len()).min(self.source.len() - self.offset);
            let work = count.div_ceil(4).max(1) as u128;
            if u128::from(remaining) < work { return Ok(idle); }
            pay_export_work(effect, work)?;
            pending.extend_from_slice(&self.source[self.offset..self.offset + count]);
            self.offset += count;
            progress.copied_bytes = count;
            self.phase = 4;
        }
        3 => {
            if u128::from(remaining) < ENCODE_BLOCK_BYTES as u128 / 4 { return Ok(idle); }
            let composite = self.composite.as_mut().unwrap();
            let data = self.data.as_mut().unwrap();
            let (pending, scaled) = (&mut data.pending, &data.scaled);
            let count = {
                let band = match self.scale.as_ref() {
                    Some(scale) => { let (width, height) = scale.destination(); Some((width, height, scale.rows().0, &scaled[..])) }
                    None => composite.band(),
                };
                let Some((width, height, first, rows)) = band else { return Err(fault("raster.export-phase").into()); };
                if self.encoder.is_none() {
                    if self.format.file_bytes(width, height).is_some_and(|bytes| bytes.div_ceil(3) * 4 > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES as u64) { return Err(fault("raster.export.too-large").into()); }
                    self.encoder = Some(ImageRowEncoder::new(self.format, width, height).map_err(|_| fault("raster.export-phase"))?);
                }
                self.encoder.as_mut().unwrap().encode(rows, first, pending).map_err(|_| fault("raster.export-phase"))?
            };
            pay_export_work(effect, count.div_ceil(4).max(1) as u128)?;
            if count == 0 {
                if let Some(scale) = self.scale.as_mut() { scale.next_band(); self.phase = 9; } else { composite.next_band(); self.phase = 2; }
            } else {
                progress.copied_bytes = count;
                if pending.len() >= BASE64_INPUT_BYTES || self.encoder.as_ref().is_some_and(ImageRowEncoder::done) { self.phase = 4; }
            }
        }
        5 if self.raw_photoshop => {
            let count = self.page_input();
            let work = count.div_ceil(4).max(1) as u128;
            if u128::from(remaining) < work { return Ok(idle); }
            pay_export_work(effect, work)?;
            let data = self.data.as_mut().unwrap();
            data.page.as_mut().unwrap().extend_from_slice(&data.pending[..count]);
            data.pending.drain(..count);
            self.emitted += count;
            progress.copied_bytes = count + data.pending.len();
            self.phase = 6;
        }
        5 => {
            const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
            let count = self.page_input();
            let work = count.div_ceil(3) as u128;
            if u128::from(remaining) < work { return Ok(idle); }
            pay_export_work(effect, work)?;
            let data = self.data.as_mut().unwrap();
            let page = data.page.as_mut().unwrap();
            for chunk in data.pending[..count].chunks(3) {
                let a = chunk[0];
                let b = chunk.get(1).copied().unwrap_or(0);
                let c = chunk.get(2).copied().unwrap_or(0);
                page.extend_from_slice(&[
                    ALPHABET[(a >> 2) as usize],
                    ALPHABET[(((a & 3) << 4) | (b >> 4)) as usize],
                    if chunk.len() > 1 { ALPHABET[(((b & 15) << 2) | (c >> 6)) as usize] } else { b'=' },
                    if chunk.len() > 2 { ALPHABET[(c & 63) as usize] } else { b'=' },
                ]);
            }
            data.pending.drain(..count);
            progress.copied_bytes = count + page.len() + data.pending.len();
            self.emitted += page.len();
            self.phase = 6;
        }
        8 => {
            pay_export_work(effect, 1)?;
            if effect.actual().is_some() { return Err(fault("raster.export-allocation-marker-occupied").into()); }
            *effect.actual() = Some(0);
            let bytes = self.reserve_scale()?;
            *effect.actual() = Some(bytes);
            progress.retained_capacity_bytes = bytes;
            self.phase = 9;
        }
        9 => {
            let units = remaining.min(SCALE_UNITS);
            pay_export_work(effect, u128::from(units))?;
            self.scale_turn(units as usize)?;
        }
        6 => return Ok(idle),
        _ => return Err(fault("raster.export-phase").into()),
    }
    Ok(RetainedCloneStep::Progress(progress))
 }
 pub fn take_page(&mut self, grant: RetainedCloneGrant) -> RetainedWorkOutcome<Option<(Vec<u8>, RetainedCloneProgress)>> {
    if !self.page_ready() {
       return RetainedWorkOutcome { result: Err(fault("raster.export-page-unavailable")), work: 0 };
    }
    let bytes = size_of::<Vec<u8>>();
    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes {
       return RetainedWorkOutcome { result: Ok(None), work: 0 };
    }
    let page = self.data.as_mut().unwrap().page.take().unwrap();
    let encoded = self.encoded();
    let pending = self.data.as_ref().unwrap().pending.len();
    self.done = encoded && pending == 0;
    self.phase = if self.done { 7 } else if encoded || pending >= BASE64_INPUT_BYTES { 4 } else { 3 };
    RetainedWorkOutcome {
       result: Ok(Some((page, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))),
       work: 1,
    }
 }
 pub fn cancel(&mut self){self.closing=true;if let Some(scale)=self.scale.as_mut(){scale.cancel()}if let Some(composite)=self.composite.as_mut(){composite.cancel()}}
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(composite)=self.composite.as_ref(){return composite.close_demands(body)}self.retirement.next_owner_demands::<ExportData>(self.data.is_some(),&None,body)}
 pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
    let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
        if !self.closing { return Err(fault("raster.export-close-intent-required").into()); }
        self.source = Vec::new();
        if let Some(composite) = self.composite.as_mut() {
            let step = RetirementPollExit::resume(composite.close_step(body, effect))?;
            if composite.terminal_is_empty() { self.composite.take(); }
            return Ok(step);
        }
        if !self.retirement.is_empty() { return RetirementPollExit::resume(self.retirement.step_granted(body, effect)); }
        let turn = self.retirement.begin_granted(&mut self.data, effect);
        Ok(turn.result?.unwrap_or(RetainedCloneStep::Complete(Default::default())))
    })();
    RetirementPollExit::settle(effect, result)
 }
 pub fn terminal_is_empty(&self)->bool{self.composite.is_none()&&self.data.is_none()&&self.retirement.is_empty()}
}
impl Drop for ImageExportWork{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"export private roots require funded close");if self.terminal_is_empty(){unsafe{ManuallyDrop::drop(&mut self.composite);ManuallyDrop::drop(&mut self.data)}}}}

#[cfg(test)]
mod json_limit_tests {
    use super::*;
    #[test]
    fn json_export_uses_the_import_file_limit() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/json-limit.json")).unwrap();
        let limit = semio_s_artifact_raster_raster_editor_commands_2::commands::import_png::MAX_FILE_BYTES as usize;
        assert_eq!(limit, fixture["maximumBytes"].as_u64().unwrap() as usize);
        for row in fixture["cases"].as_array().unwrap() {
            let kind = if row["kind"] == "json" { DocumentExport::Json } else { DocumentExport::Svg };
            assert_eq!(json_export_too_large(kind, row["bytes"].as_u64().unwrap() as usize), row["refused"].as_bool().unwrap());
        }
    }
}
