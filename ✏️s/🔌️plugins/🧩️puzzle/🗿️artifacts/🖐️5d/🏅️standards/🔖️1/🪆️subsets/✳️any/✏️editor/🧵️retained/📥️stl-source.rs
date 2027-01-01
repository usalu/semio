//! 📬️ Stages GLB framing from the same authorized document revision as assembly export.
use semio_framework_job::{close_original_effect_step, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::app::{DocumentCurrentByteReadSession, DocumentOriginalReadAuthority, DOCUMENT_CURRENT_BYTE_PAGE_BYTES};
use semio_s_plugin_puzzle_assembly::glb_triangles::scene::{GlbSceneLayout, GlbSceneScan};
use semio_s_plugin_puzzle_assembly::glb_stl_pump::StreamingStlPump;
use super::stl_output_sink::StlByteProducer;

/// 🚦️ Read progress without lending the producer a pending receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderProgress { Running, Parked, Ready, Unsupported }

/// 🔐️ Owns the framing reader until the same authenticated session can drive metadata and BIN reads.
pub struct MountedGlbHeaders {
    read: DocumentCurrentByteReadSession,
    scan: GlbSceneScan,
    layout: Option<GlbSceneLayout>,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn framing_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<GlbSceneScan>() + size_of::<Option<GlbSceneLayout>>(), depth: 1, ..Default::default() }
}

impl MountedGlbHeaders {
    const BOOKKEEPING: usize = size_of::<GlbSceneScan>() + size_of::<Option<GlbSceneLayout>>();

    /// 📏️ Quotes the original read and its small resident framing cursor.
    pub fn begin_demand() -> Result<RetirementDemand, ValueError> {
        DocumentCurrentByteReadSession::begin_with_copy_demand(Self::BOOKKEEPING)
    }

    /// 🎟️ Starts from the mounted export's existing document authority.
    pub fn begin(authority: &DocumentOriginalReadAuthority, url: &str, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        Self::begin_in_frame(authority, url, cx, 0)
    }

    /// 📏️ Quotes the framing lease and a caller's enclosing inline frame.
    pub fn begin_in_frame_demand(bookkeeping: usize) -> Result<RetirementDemand, ValueError> {
        let copy = Self::BOOKKEEPING.checked_add(bookkeeping).ok_or_else(|| invalid("stl-header-birth-overflow"))?;
        DocumentCurrentByteReadSession::begin_with_copy_demand(copy)
    }

    /// 🎟️ Starts the original header scan inside a caller-owned retained frame.
    pub fn begin_in_frame(authority: &DocumentOriginalReadAuthority, url: &str, cx: &mut StepContext<'_>, bookkeeping: usize) -> Result<Option<Self>, OriginalTurnFailure> {
        let length = DocumentCurrentByteReadSession::declared_length(url).ok_or_else(|| invalid("invalid-glb-source-url"))?;
        let scan = GlbSceneScan::new(length).map_err(invalid)?;
        let copy = Self::BOOKKEEPING.checked_add(bookkeeping).ok_or_else(|| invalid("stl-header-birth-overflow"))?;
        Ok(DocumentCurrentByteReadSession::begin_with_copy(authority, url, cx, copy)?.map(|read| Self { read, scan, layout: None }))
    }

    /// 📐️ Quotes only the next receipt, framing update or retirement.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some((offset, _)) = self.read.page() {
            if self.scan.next_range().is_some_and(|range| range.start == offset) {
                return Ok(framing_demand());
            }
        }
        if self.read.has_page_request() { self.read.demand(body) }
        else if self.layout.is_some() { Ok(RetirementDemand::default()) }
        else { Ok(DocumentCurrentByteReadSession::request_demand()) }
    }

    /// 📥️ Advances at most one authenticated framing operation.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<HeaderProgress, OriginalTurnFailure> {
        if let Some((offset, bytes)) = self.read.page() {
            if offset == 0 && !bytes.starts_with(b"glTF") { return Ok(HeaderProgress::Unsupported); }
            if self.scan.next_range().is_some_and(|range| range.start == offset) {
                let demand = framing_demand();
                if cx.is_cancelled() || cx.should_yield() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) {
                    return Ok(HeaderProgress::Running);
                }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                if self.scan.accept(offset, bytes).map_err(|error| semio_plugin::Fault::from(error.as_str()))?.is_some() {
                    return Err(invalid("glb-source-header-parsed-payload").into());
                }
                if let Some(layout) = self.scan.take_layout() { self.layout = Some(layout); }
                return Ok(HeaderProgress::Running);
            }
            self.read.retire_page(cx)?;
            return Ok(HeaderProgress::Running);
        }
        if self.read.page_is_retiring() {
            self.read.retire_page(cx)?;
            return Ok(HeaderProgress::Running);
        }
        if self.read.has_page_request() {
            self.read.advance(cx)?;
            if self.read.refused() { return Err(invalid("glb-source-read-refused").into()); }
            return Ok(if self.read.waiting() { HeaderProgress::Parked } else { HeaderProgress::Running });
        }
        if self.layout.is_some() { return Ok(HeaderProgress::Ready); }
        let range = self.scan.next_range().ok_or_else(|| invalid("glb-source-header-range-missing"))?;
        self.read.request_page(range.start, range.len(), cx)?;
        Ok(HeaderProgress::Running)
    }

    /// 🧾️ Whether the framing receipts have retired and the authenticated layout is ready.
    pub fn ready(&self) -> bool { self.layout.is_some() && !self.read.has_page_request() }

    /// ♻️ Whether the original reader has no remaining aliases or pages.
    pub fn terminal_is_empty(&self) -> bool { self.read.terminal_is_empty() }

    /// 📦️ Relinquishes framing only after the last page owner has retired.
    pub fn into_layout(self) -> Result<(GlbSceneLayout, DocumentCurrentByteReadSession), Self> {
        if self.read.has_page_request() { return Err(self); }
        match self.layout {
            Some(layout) => Ok((layout, self.read)),
            None => Err(self),
        }
    }

    /// 📏️ Quotes the next unit of cancellation or retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.read.close_demand(body) }

    /// 🛑️ Cancels or retires the same original document range.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { self.read.close(cx) }
}


/// 📜️ An original metadata receipt kept alongside the still-revocable document read.
pub struct MountedGlbMetadata {
    layout: GlbSceneLayout,
    read: DocumentCurrentByteReadSession,
    json: Option<ControlledRetirement<Vec<u8>>>,
}

impl MountedGlbMetadata {
    /// 🧾️ Moves an authenticated header reader into the exact metadata stage.
    pub fn from_headers(headers: MountedGlbHeaders) -> Result<Self, MountedGlbHeaders> {
        let Some(layout) = headers.layout else { return Err(headers); };
        if !headers.ready() || !Self::accepts_layout(layout, &headers.read) { return Err(headers); }
        headers.into_layout().map(|(layout, read)| Self { layout, read, json: None })
    }

    fn accepts_layout(layout: GlbSceneLayout, read: &DocumentCurrentByteReadSession) -> bool {
        !read.has_page_request() && layout.metadata.kind == *b"JSON"
            && (1..=DOCUMENT_CURRENT_BYTE_PAGE_BYTES).contains(&layout.metadata.length)
            && layout.metadata.offset.checked_add(layout.metadata.length).is_some_and(|end| end <= layout.bin.offset)
            && layout.bin.offset.checked_add(layout.bin.length).is_some_and(|end| end <= read.length())
    }

    /// 📦️ Continues from the exact layout produced by the retired header receipts.
    pub fn from_layout(layout: GlbSceneLayout, read: DocumentCurrentByteReadSession) -> Result<Self, DocumentCurrentByteReadSession> {
        if !Self::accepts_layout(layout, &read) { return Err(read); }
        Ok(Self { layout, read, json: None })
    }

    /// 📏️ Quotes the next admission or transfer from the exact original file range.
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.json.is_some() { return Ok(RetirementDemand::default()); }
        if self.read.page().is_some() {
            let mut demand = DocumentCurrentByteReadSession::transfer_page_demand();
            demand.copy_bytes += size_of::<Option<ControlledRetirement<Vec<u8>>>>();
            return Ok(demand);
        }
        if self.read.has_page_request() { self.read.demand(body) } else { Ok(DocumentCurrentByteReadSession::request_demand()) }
    }

    /// 📥️ Advances one original JSON metadata receipt without decoding it on the I/O turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<HeaderProgress, OriginalTurnFailure> {
        self.read.validate_source(cx)?;
        if self.json.is_some() { return Ok(HeaderProgress::Ready); }
        if let Some((offset, bytes)) = self.read.page() {
            if (offset, bytes.len()) != (self.layout.metadata.offset, self.layout.metadata.length) {
                return Err(invalid("stl-metadata-receipt-changed").into());
            }
            if let Some(bytes) = self.read.transfer_page_with_copy(cx, size_of::<Option<ControlledRetirement<Vec<u8>>>>())? {
                self.json = Some(ControlledRetirement::retain(bytes));
                return Ok(HeaderProgress::Ready);
            }
            return Ok(HeaderProgress::Running);
        }
        if self.read.has_page_request() {
            self.read.advance(cx)?;
            if self.read.refused() { return Err(invalid("stl-metadata-read-refused").into()); }
            return Ok(if self.read.waiting() { HeaderProgress::Parked } else { HeaderProgress::Running });
        }
        self.read.request_page(self.layout.metadata.offset, self.layout.metadata.length, cx)?;
        Ok(HeaderProgress::Running)
    }

    /// 📖️ Borrows the exact JSON metadata from its original owned reply.
    pub fn json(&self, cx: &StepContext<'_>) -> Result<Option<&str>, ValueError> {
        self.json_bytes(cx)?.map(|bytes| std::str::from_utf8(bytes).map_err(|_| invalid("invalid-stl-metadata-utf8"))).transpose()
    }

    /// 📖️ Borrows the stable receipt bytes for the native decoder's original Source turn.
    pub fn json_bytes(&self, cx: &StepContext<'_>) -> Result<Option<&[u8]>, ValueError> {
        self.read.validate_source(cx)?;
        Ok(self.json_bytes_for_demand())
    }

    pub(super) fn json_bytes_for_demand(&self) -> Option<&[u8]> {
        self.json.as_ref().and_then(ControlledRetirement::original).map(Vec::as_slice)
    }

    /// 📍️ The verified physical chunk layout for the borrowed metadata.
    pub fn layout(&self) -> GlbSceneLayout { self.layout }

    /// 📏️ Quotes the next controlled metadata release.
    pub fn retire_json_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.json.as_ref() {
            Some(json) if !json.terminal_is_empty() => json.next_demand(body),
            _ => Ok(RetirementDemand::default()),
        }
    }

    /// ♻️ Returns the metadata receipt after the funded decoder has released its borrow.
    pub fn retire_json(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.read.validate_source(cx)?;
        let Some(json) = self.json.as_mut() else { return Ok(true); };
        if json.terminal_is_empty() { return Ok(true); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = json.next_demand(body)?;
        if !cx.retirement_should_yield() && stage_fits(cx, demand) {
            close_original_effect_step(cx, demand, |effect| json.step(body, effect))?;
        }
        Ok(json.terminal_is_empty())
    }

    /// 📦️ Moves the same authorized lease on to BIN page acquisition after metadata retirement.
    pub fn into_bin(self) -> Result<MountedStlPages, Self> {
        if !self.json.as_ref().is_some_and(ControlledRetirement::terminal_is_empty) {
            return Err(self);
        }
        let Self { layout, read, json } = self;
        MountedStlPages::new(layout, read).map_err(|read| Self { layout, read, json })
    }

    /// ♻️ The read session and any transferred metadata have retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.read.terminal_is_empty() && self.json.as_ref().is_none_or(ControlledRetirement::terminal_is_empty)
    }

    /// 📏️ Quotes the next cancellation or metadata release.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.read.terminal_is_empty() { self.read.close_demand(body) } else { self.retire_json_demand(body) }
    }

    /// 🛑️ Retires both the original I/O scope and any decoded source receipt.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.read.terminal_is_empty() {
            self.read.close(cx)?;
            return Ok(false);
        }
        self.retire_json(cx)
    }
}

impl StlByteProducer for StreamingStlPump {
    fn total_bytes(&self) -> u64 { StreamingStlPump::total_bytes(self) }
    fn has_output(&self) -> bool { StreamingStlPump::has_output(self) }
    fn is_complete(&self) -> bool { self.finish().is_ok() }
    fn drain(&mut self, output: &mut [u8]) -> usize { StreamingStlPump::drain(self, output) }
}

#[derive(semio_framework_value::RetireOwned)]
struct BinPage { start: usize, bytes: Vec<u8> }

impl BinPage {
    fn contains(&self, offset: usize) -> bool {
        offset.checked_sub(self.start).is_some_and(|index| index < self.bytes.len())
    }
}

/// 🚦️ Reports whether the STL pump needs another input primitive, a host reply, or output space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinProgress { Running, Parked, NeedPrimitive, OutputReady }

/// 🗃️ Keeps two authenticated BIN windows so indices and positions can remain resident together.
/// Source chunks are transferred directly from the original receiver and evicted under paid retirement.
pub struct MountedStlPages {
    layout: GlbSceneLayout,
    read: DocumentCurrentByteReadSession,
    pages: [Option<BinPage>; 2],
    recent: usize,
    retiring: Option<ControlledRetirement<BinPage>>,
}

const STORE_COPY_BYTES: usize = size_of::<Option<BinPage>>() + size_of::<usize>();

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn stage_fits(cx: &StepContext<'_>, demand: RetirementDemand) -> bool {
    cx.retained_grant().maximum_items != 0 && cx.retained_work_can_enter(demand)
}

fn paid(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

impl MountedStlPages {
    /// 🎟️ Reuses the document session after its header and metadata receipts have retired.
    pub fn new(layout: GlbSceneLayout, read: DocumentCurrentByteReadSession) -> Result<Self, DocumentCurrentByteReadSession> {
        if read.has_page_request() || layout.bin.kind != *b"BIN\0" || layout.bin.offset.checked_add(layout.bin.length).is_none_or(|end| end > read.length()) {
            return Err(read);
        }
        Ok(Self { layout, read, pages: [None, None], recent: 0, retiring: None })
    }

    fn hit(&self, offset: usize) -> Option<usize> {
        self.pages.iter().position(|page| page.as_ref().is_some_and(|page| page.contains(offset)))
    }

    fn vacancy(&self) -> Option<usize> { self.pages.iter().position(Option::is_none) }

    fn eviction_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        match self.retiring.as_ref() {
            Some(page) if !page.terminal_is_empty() => page.next_demand(body),
            _ => Ok(fixed(size_of::<Option<BinPage>>() + size_of::<Option<ControlledRetirement<BinPage>>>())),
        }
    }

    fn retire_slot(&mut self, slot: usize, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.eviction_demand(body)?;
        if cx.retirement_should_yield() || !stage_fits(cx, demand) { return Ok(()); }
        match self.retiring.as_mut() {
            Some(page) if !page.terminal_is_empty() => {
                close_original_effect_step(cx, demand, |effect| page.step(body, effect))?;
            }
            Some(_) => {
                paid(cx, demand)?;
                self.retiring = None;
            }
            None => {
                paid(cx, demand)?;
                self.retiring = self.pages[slot].take().map(ControlledRetirement::retain);
            }
        }
        Ok(())
    }

    /// 📐️ Integrates input-page custody with the next byte range requested by the STL pump.
    pub fn demand(&self, pump: &StreamingStlPump, body: usize) -> Result<RetirementDemand, ValueError> {
        let Some(range) = pump.next_range() else { return Ok(RetirementDemand::default()); };
        if self.retiring.is_some() { return self.eviction_demand(body); }
        if self.hit(range.start).is_some() { return Ok(fixed(size_of::<StreamingStlPump>() + size_of::<usize>())); }
        if self.read.page().is_some() {
            let mut demand = DocumentCurrentByteReadSession::transfer_page_demand();
            demand.copy_bytes += STORE_COPY_BYTES;
            return Ok(demand);
        }
        if self.read.has_page_request() { return self.read.demand(body); }
        if self.vacancy().is_none() { return self.eviction_demand(body); }
        Ok(DocumentCurrentByteReadSession::request_demand())
    }

    /// 📥️ Advances one original byte-page transfer or a bounded burst of scalar decoding.
    pub fn advance(&mut self, pump: &mut StreamingStlPump, cx: &mut StepContext<'_>) -> Result<BinProgress, OriginalTurnFailure> {
        self.read.validate_source(cx)?;
        if pump.has_output() { return Ok(BinProgress::OutputReady); }
        let Some(range) = pump.next_range() else { return Ok(BinProgress::NeedPrimitive); };
        if self.retiring.is_some() {
            self.retire_slot(1 - self.recent, cx)?;
        } else if self.hit(range.start).is_some() {
            for _ in 0..32 {
                let Some(range) = pump.next_range() else { break; };
                let Some(slot) = self.hit(range.start) else { break; };
                let demand = fixed(size_of::<StreamingStlPump>() + size_of::<usize>());
                if cx.is_cancelled() || cx.should_yield() || !stage_fits(cx, demand) { break; }
                let page = self.pages[slot].as_ref().ok_or_else(|| invalid("stl-bin-cache-slot-missing"))?;
                let prefix = self.layout.page_prefix(page.start, &page.bytes, range.clone()).map_err(invalid)?;
                paid(cx, demand)?;
                pump.advance(range.start, prefix).map_err(invalid)?;
                self.recent = slot;
                if pump.has_output() { return Ok(BinProgress::OutputReady); }
            }
        } else if let Some((start, _)) = self.read.page() {
            let slot = self.vacancy().ok_or_else(|| invalid("stl-bin-cache-full-after-read"))?;
            if !self.layout.bin_page(range, DOCUMENT_CURRENT_BYTE_PAGE_BYTES).is_ok_and(|page| page.start == start) {
                return Err(invalid("stl-bin-receipt-page-mismatch").into());
            }
            if let Some(bytes) = self.read.transfer_page_with_copy(cx, STORE_COPY_BYTES)? {
                self.pages[slot] = Some(BinPage { start, bytes });
                self.recent = slot;
            }
        } else if self.read.has_page_request() {
            self.read.advance(cx)?;
            if self.read.refused() { return Err(invalid("stl-bin-read-refused").into()); }
            if self.read.waiting() { return Ok(BinProgress::Parked); }
        } else if self.vacancy().is_none() {
            self.retire_slot(1 - self.recent, cx)?;
        } else {
            let page = self.layout.bin_page(range, DOCUMENT_CURRENT_BYTE_PAGE_BYTES).map_err(invalid)?;
            self.read.request_page(page.start, page.len(), cx)?;
        }
        Ok(BinProgress::Running)
    }

    /// 🛂️ Checks that the placed piece is consumed by its initiating Source.
    pub fn validate_source(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.read.validate_source(cx) }

    /// ♻️ All read and local page ownership has retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.read.terminal_is_empty() && self.retiring.is_none() && self.pages.iter().all(Option::is_none)
    }

    /// 📏️ Quotes the next read cancellation or retained page retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.read.terminal_is_empty() { return self.read.close_demand(body); }
        if self.retiring.is_some() || self.pages.iter().any(Option::is_some) { return self.eviction_demand(body); }
        Ok(RetirementDemand::default())
    }

    /// 🛑️ Closes the original session, then retires each local window before releasing the cache.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.read.terminal_is_empty() { self.read.close(cx)?; return Ok(false); }
        if let Some(slot) = self.pages.iter().position(Option::is_some).or_else(|| self.retiring.is_some().then_some(0)) {
            self.retire_slot(slot, cx)?;
            return Ok(false);
        }
        Ok(true)
    }
}
