//! 🧭️ Zero-copy, fixed-work PSD header and counted-section admission.
use super::{layer_record, raw_composite_extent, PsdColorMode, PsdError, PsdLimits, PsdRect, PsdResourceCursor, PsdVersion, Reader};

/// 📋️ Validated fixed header fields.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub struct PsdHeader { pub version: PsdVersion, pub channels: u16, pub width: u32, pub height: u32, pub depth: u16, pub source_color_mode: PsdColorMode }

/// 📦️ A borrowed section in original file order.
pub enum PsdSection<'a> { Colour(&'a [u8]), Resources(&'a [u8]), Layers(&'a [u8]), Composite(&'a [u8]) }
impl<'a> PsdSection<'a> {
    /// 📎️ The exact original bytes belonging to this section.
    pub fn bytes(&self) -> &'a [u8] { match self { Self::Colour(v) | Self::Resources(v) | Self::Layers(v) | Self::Composite(v) => v } }
}

/// 🧭️ Borrows the input; each section turn reads at most one fixed-width length.
pub struct PsdAdmission<'a> { header: PsdHeader, file: Reader<'a>, next: u8 }
impl<'a> PsdAdmission<'a> {
    /// 🎟️ Validates the fixed 26-byte header without allocating or scanning sections.
    pub fn new(bytes: &'a [u8], limits: PsdLimits) -> Result<Self, PsdError> {
        if bytes.len() > limits.maximum_file_bytes { return Err(PsdError::Limit { what: "file bytes", requested: bytes.len() as u64, limit: limits.maximum_file_bytes as u64 }) }
        if !bytes.starts_with(b"8BPS") { return Err(PsdError::NotPsd) }
        let mut file = Reader::new(bytes, "the header"); file.take(4)?;
        let version = match file.u16()? { 1 => PsdVersion::Psd, 2 => PsdVersion::Psb, other => return Err(PsdError::UnsupportedVersion(other)) };
        file.take(6)?; let channels = file.u16()?; let height = file.u32()?; let width = file.u32()?; let depth = file.u16()?;
        let source_color_mode = match file.u16()? { 1 => PsdColorMode::Grayscale, 2 => PsdColorMode::Indexed, 3 => PsdColorMode::Rgb, 4 => PsdColorMode::Cmyk, other => return Err(PsdError::UnsupportedColorMode(other)) };
        if depth != 8 && depth != 16 || depth == 16 && source_color_mode == PsdColorMode::Indexed { return Err(PsdError::UnsupportedDepth(depth)) }
        if !(1..=56).contains(&channels) || usize::from(channels) < source_color_mode.channels() { return Err(PsdError::Malformed("the channel count")) }
        let maximum = version.maximum_dimension().min(limits.maximum_dimension);
        for side in [width, height] {
            if side == 0 { return Err(PsdError::Malformed("the document size")) }
            if side > maximum { return Err(PsdError::Limit { what: "document side in pixels", requested: u64::from(side), limit: u64::from(maximum) }) }
        }
        Ok(Self { header: PsdHeader { version, channels, width, height, depth, source_color_mode }, file, next: 0 })
    }
    /// 📋️ Returns the validated header without exposing mutable parser state.
    pub fn header(&self) -> PsdHeader { self.header }
    /// ⏭️ Admits one section without scanning its contents; errors leave the cursor unchanged.
    pub fn next_section(&mut self) -> Result<Option<PsdSection<'a>>, PsdError> {
        let mut file = self.file;
        let section = match self.next {
            0 => PsdSection::Colour(file.section(false, "the colour mode data")?.rest()),
            1 => PsdSection::Resources(file.section(false, "the image resources")?.rest()),
            2 => PsdSection::Layers(file.section(self.header.version == PsdVersion::Psb, "the layer section")?.rest()),
            3 => PsdSection::Composite(file.rest()),
            _ => return Ok(None),
        };
        self.file = file; self.next += 1; Ok(Some(section))
    }
}

/// 🧷️ A section's original byte offsets within its owned source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct PsdSourceSpan { pub start: usize, pub end: usize }

/// 📤️ Returns custody when the fixed header cannot be admitted.
#[derive(Debug)]
pub struct PsdSourceAdmissionFailure { pub bytes: Vec<u8>, pub error: PsdError }

/// ⚠️ Failed work charged by a source turn.
#[derive(Debug)]
pub struct PsdSourceFailure { pub work: usize, pub error: PsdError }

/// 📊️ One bounded source-admission turn.
pub struct PsdSourceTurn { pub work: usize, pub section: Option<PsdSourceSpan>, pub done: bool }

/// 🧾️ A resource record's identity and original source spans.
pub struct PsdSourceResource { pub signature: [u8; 4], pub id: u16, pub name: PsdSourceSpan, pub data: PsdSourceSpan }

/// 📊️ One bounded resource-header turn.
pub struct PsdSourceResourceTurn { pub work: usize, pub record: Option<PsdSourceResource>, pub done: bool }

/// 🧱️ Original record metadata and source ranges.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub struct PsdSourceLayerRecord { pub rect: PsdRect, pub blend_key: [u8; 4], pub opacity: u8, pub clipping: u8, pub flags: u8, pub channels: PsdSourceSpan, pub extra: PsdSourceSpan }

/// 📊️ One bounded layer framing or record turn.
pub struct PsdSourceLayerStart { pub work: usize, pub count: usize, pub merged_alpha: bool }
/// ⏭️ One bounded layer-record turn.
pub struct PsdSourceLayerTurn { pub work: usize, pub record: Option<PsdSourceLayerRecord>, pub done: bool }
#[derive(semio_framework_value::RetireOwned)]
struct LayerState { at: usize, end: usize, count: usize, read: usize, merged_alpha: bool }

/// 🖼️ Raw merged-image extent and work charged by admission.
pub struct PsdRawCompositeStart { pub work: usize, pub width: u32, pub height: u32, pub output_bytes: usize }
/// 📊️ Pixel work completed by one raw composite turn.
pub struct PsdRawCompositeTurn { pub work: usize, pub done: bool }
#[derive(semio_framework_value::RetireOwned)]
struct RawComposite { start: usize, pixels: usize, at: usize, alpha: bool, sample_bytes: usize }

/// 📦️ Owns the original immutable bytes and resumes section admission without self-borrowing.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdOwnedAdmission { bytes: Vec<u8>, header: PsdHeader, at: usize, next: u8, cancelled: bool, colour: Option<PsdSourceSpan>, resources: Option<PsdSourceSpan>, resource_at: usize, resource_count: usize, maximum_resources: usize, layers: Option<PsdSourceSpan>, layer_state: Option<LayerState>, maximum_layers: usize, composite: Option<PsdSourceSpan>, raw: Option<RawComposite>, composite_only: bool, maximum_decoded_bytes: u64 }
impl PsdOwnedAdmission {
    /// 🎟️ Takes custody of an existing allocation and validates its fixed header.
    pub fn new(bytes: Vec<u8>, limits: PsdLimits) -> Result<Self, PsdSourceAdmissionFailure> {
        let header = match PsdAdmission::new(&bytes, limits) { Ok(admission) => admission.header(), Err(error) => return Err(PsdSourceAdmissionFailure { bytes, error }) };
        Ok(Self { bytes, header, at: 26, next: 0, cancelled: false, colour: None, resources: None, resource_at: 0, resource_count: 0, maximum_resources: limits.maximum_blocks, layers: None, layer_state: None, maximum_layers: limits.maximum_layers, composite: None, raw: None, composite_only: limits.composite_only, maximum_decoded_bytes: limits.maximum_decoded_bytes })
    }
    /// 📋️ Returns the validated header.
    pub fn header(&self) -> PsdHeader { self.header }
    /// 📎️ Borrows the exact source held by this owner.
    pub fn bytes(&self) -> &[u8] { &self.bytes }
    /// ⏭️ Admits at most one section per work unit without allocating or scanning payloads.
    pub fn advance(&mut self, budget: usize) -> Result<PsdSourceTurn, PsdSourceFailure> {
        if self.cancelled { return Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled }) }
        if budget == 0 || self.next == 4 { return Ok(PsdSourceTurn { work: 0, section: None, done: self.next == 4 }) }
        let mut admission = PsdAdmission { header: self.header, file: Reader { bytes: &self.bytes, at: self.at, context: "the header" }, next: self.next };
        let section = admission.next_section().and_then(|value| value.ok_or(PsdError::Malformed("the source section"))).map_err(|error| PsdSourceFailure { work: 1, error })?;
        let start = section.bytes().as_ptr() as usize - self.bytes.as_ptr() as usize;
        let end = start + section.bytes().len();
        self.at = admission.file.at; self.next = admission.next;
        if self.next == 1 { self.colour = Some(PsdSourceSpan { start, end }); }
        if self.next == 2 { self.resources = Some(PsdSourceSpan { start, end }); }
        if self.next == 3 { self.layers = Some(PsdSourceSpan { start, end }); }
        if self.next == 4 { self.composite = Some(PsdSourceSpan { start, end }); }
        Ok(PsdSourceTurn { work: 1, section: Some(PsdSourceSpan { start, end }), done: self.next == 4 })
    }
    /// 🧾️ Admits one original resource header per work unit without copying its payload.
    pub fn advance_resource(&mut self, budget: usize) -> Result<PsdSourceResourceTurn, PsdSourceFailure> {
        if self.cancelled { return Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled }) }
        let span = self.resources.ok_or(PsdSourceFailure { work: 0, error: PsdError::Malformed("an unadmitted resource section") })?;
        let section = &self.bytes[span.start..span.end];
        if budget == 0 || self.resource_at == section.len() { return Ok(PsdSourceResourceTurn { work: 0, record: None, done: self.resource_at == section.len() }) }
        let mut cursor = PsdResourceCursor::resume(section, self.resource_at, self.resource_count, self.maximum_resources);
        let record = cursor.next_record().and_then(|value| value.ok_or(PsdError::Malformed("the resource record"))).map_err(|error| PsdSourceFailure { work: 1, error })?;
        let source_span = |slice: &[u8]| { let start = slice.as_ptr() as usize - self.bytes.as_ptr() as usize; PsdSourceSpan { start, end: start + slice.len() } };
        let result = PsdSourceResource { signature: record.signature, id: record.id, name: source_span(record.name), data: source_span(record.data) };
        self.resource_at = cursor.position(); self.resource_count += 1;
        Ok(PsdSourceResourceTurn { work: 1, record: Some(result), done: self.resource_at == section.len() })
    }
    /// 🎟️ Frames the primary layer-info records in one fixed-work turn.
    pub fn begin_layer_records(&mut self, budget: usize) -> Result<PsdSourceLayerStart, PsdSourceFailure> {
        if self.cancelled { return Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled }) }
        if let Some(state) = &self.layer_state { return Ok(PsdSourceLayerStart { work: 0, count: state.count, merged_alpha: state.merged_alpha }) }
        let span = self.layers.ok_or(PsdSourceFailure { work: 0, error: PsdError::Malformed("an unadmitted layer section") })?;
        if budget == 0 { return Ok(PsdSourceLayerStart { work: 0, count: 0, merged_alpha: false }) }
        let parse = || -> Result<LayerState, PsdError> {
            let mut section = Reader::new(&self.bytes[span.start..span.end], "the layer section");
            if section.left() == 0 { return Ok(LayerState { at: span.start, end: span.start, count: 0, read: 0, merged_alpha: false }) }
            let mut info = section.section(self.header.version == PsdVersion::Psb, "the layer info")?;
            let start = info.bytes.as_ptr() as usize - self.bytes.as_ptr() as usize;
            if info.left() == 0 { return Ok(LayerState { at: start, end: start, count: 0, read: 0, merged_alpha: false }) }
            let (count, merged_alpha) = layer_record::read_info_header(&mut info, self.maximum_layers)?;
            Ok(LayerState { at: start + info.at, end: start + info.bytes.len(), count, read: 0, merged_alpha })
        };
        let state = parse().map_err(|error| PsdSourceFailure { work: 1, error })?;
        let result = PsdSourceLayerStart { work: 1, count: state.count, merged_alpha: state.merged_alpha };
        self.layer_state = Some(state); Ok(result)
    }
    /// 🔒️ Refuses unrepresented document-level colour, resource and global-layer data.
    pub fn validate_editable_scope(&self) -> Result<(),PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }
        let colour=self.colour.ok_or(PsdError::Malformed("unadmitted colour section"))?;let resources=self.resources.ok_or(PsdError::Malformed("unadmitted resource section"))?;let layers=self.layers.ok_or(PsdError::Malformed("unadmitted layer section"))?;
        if self.composite.is_none() || self.resource_at!=resources.end-resources.start { return Err(PsdError::Malformed("unvalidated document sections")) }
        if colour.start!=colour.end || resources.start!=resources.end { return Err(PsdError::Malformed("unsupported document colour or resources")) }
        if layers.start==layers.end { return Ok(()) }let state=self.layer_state.as_ref().ok_or(PsdError::Malformed("unframed layer records"))?;if state.read!=state.count || state.end>layers.end { return Err(PsdError::Malformed("incomplete layer records")) }
        let tail=&self.bytes[state.end..layers.end];if !tail.is_empty() && (tail.len()!=4 || tail.iter().any(|byte|*byte!=0)) { return Err(PsdError::Malformed("unsupported global layer data")) }Ok(())
    }
    /// 🛡️ Whether editable layer planning may consume this original source.
    pub fn editable_layer_source_ready(&self) -> bool { !self.cancelled && !self.composite_only && self.resources.is_some_and(|span| self.resource_at == span.end - span.start) && self.layer_state.as_ref().is_some_and(|state| state.read == 0) }
    /// 📍️ Current record cursor, enclosing extent, count and consumed records.
    pub fn layer_record_position(&self) -> Option<(usize, usize, usize, usize)> { self.layer_state.as_ref().map(|state| (state.at, state.end, state.count, state.read)) }
    /// 🧱️ Reads one record with the decoder's shared bounded parser.
    pub fn advance_layer_record(&mut self, budget: usize) -> Result<PsdSourceLayerTurn, PsdSourceFailure> {
        if self.cancelled { return Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled }) }
        let state = self.layer_state.as_ref().ok_or(PsdSourceFailure { work: 0, error: PsdError::Malformed("unframed layer records") })?;
        if budget == 0 || state.read == state.count { return Ok(PsdSourceLayerTurn { work: 0, record: None, done: state.read == state.count }) }
        let mut info = Reader::new(&self.bytes[state.at..state.end], "the layer info");
        let record = layer_record::read(&mut info, self.header.version).map_err(|error| PsdSourceFailure { work: 1, error })?;
        let source_span = |slice: &[u8]| { let start = slice.as_ptr() as usize - self.bytes.as_ptr() as usize; PsdSourceSpan { start, end: start + slice.len() } };
        let result = PsdSourceLayerRecord { rect: record.rect, blend_key: record.blend_key, opacity: record.opacity, clipping: record.clipping, flags: record.flags, channels: source_span(record.channel_table.bytes()), extra: source_span(record.extra) };
        let state = self.layer_state.as_mut().expect("framed layer records"); state.at += info.at; state.read += 1;
        Ok(PsdSourceLayerTurn { work: 1, record: Some(result), done: state.read == state.count })
    }
    /// 🎟️ Admits an explicitly flattened, raw RGB8 merged image without allocating output.
    pub fn begin_raw_composite(&mut self, budget: usize) -> Result<PsdRawCompositeStart, PsdSourceFailure> {
        if self.cancelled { return Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled }) }
        if let Some(raw) = &self.raw { return Ok(PsdRawCompositeStart { work: 0, width: self.header.width, height: self.header.height, output_bytes: raw.pixels * 4 }) }
        let span = self.composite.ok_or(PsdSourceFailure { work: 0, error: PsdError::Malformed("an unadmitted composite") })?;
        let resources = self.resources.ok_or(PsdSourceFailure { work: 0, error: PsdError::Malformed("an unadmitted resource section") })?;
        if self.resource_at != resources.end - resources.start { return Err(PsdSourceFailure { work: 0, error: PsdError::Malformed("unvalidated image resources") }) }
        if budget == 0 { return Ok(PsdRawCompositeStart { work: 0, width: self.header.width, height: self.header.height, output_bytes: 0 }) }
        let parse = || -> Result<RawComposite, PsdError> {
            if !self.composite_only || self.header.source_color_mode != PsdColorMode::Rgb || !(self.header.depth == 8 || self.header.depth == 16) || !(3..=4).contains(&self.header.channels) { return Err(PsdError::Malformed("the raw RGB8 composite subset")) }
            let mut reader = Reader::new(&self.bytes[span.start..span.end], "the composite image");
            let compression = reader.u16()?; if compression != 0 { return Err(PsdError::UnsupportedCompression(compression)) }
            let sample_bytes = usize::from(self.header.depth / 8);
            let pixels = raw_composite_extent(self.header.width as usize, self.header.height as usize, sample_bytes, usize::from(self.header.channels), reader.left())? / sample_bytes;
            let output = pixels.checked_mul(4).ok_or(PsdError::Malformed("the composite extent"))?;
            if output as u64 > self.maximum_decoded_bytes { return Err(PsdError::Limit { what: "decoded bytes", requested: output as u64, limit: self.maximum_decoded_bytes }) }
            Ok(RawComposite { start: span.start + reader.at, pixels, at: 0, alpha: self.header.channels == 4, sample_bytes })
        };
        let raw = parse().map_err(|error| PsdSourceFailure { work: 1, error })?;
        let result = PsdRawCompositeStart { work: 1, width: self.header.width, height: self.header.height, output_bytes: raw.pixels * 4 };
        self.raw = Some(raw); Ok(result)
    }
    /// ▶️ Writes at most the budgeted pixel count into the caller's current output chunk.
    pub fn advance_raw_composite(&mut self, output: &mut [u8], budget: usize) -> Result<PsdRawCompositeTurn, PsdSourceFailure> {
        if self.cancelled { return Err(PsdSourceFailure { work: 0, error: PsdError::Cancelled }) }
        let raw = self.raw.as_mut().ok_or(PsdSourceFailure { work: 0, error: PsdError::Malformed("an unadmitted raw composite") })?;
        let count = budget.min(output.len() / 4).min(raw.pixels - raw.at);
        for index in 0..count {
            let pixel = raw.at + index; let start = raw.start;
            let sample = |channel: usize| { let at = start + (channel * raw.pixels + pixel) * raw.sample_bytes; if raw.sample_bytes == 1 { self.bytes[at] } else { let value = u32::from(u16::from_be_bytes([self.bytes[at], self.bytes[at + 1]])); ((value * 255 + 32767) / 65535) as u8 } };
            output[index * 4..index * 4 + 4].copy_from_slice(&[sample(0), sample(1), sample(2), if raw.alpha { sample(3) } else { 255 }]);
        }
        raw.at += count; Ok(PsdRawCompositeTurn { work: count, done: raw.at == raw.pixels })
    }
    /// 🛑️ Prevents further admission while retaining source custody for retirement.
    pub fn cancel(&mut self) { self.cancelled = true; }
    /// 📤️ Returns the original allocation to its caller for retirement or transfer.
    pub fn into_bytes(self) -> Vec<u8> { self.bytes }
}

/// 🖼️ A completed owned straight-RGBA8 flattened image.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRawImage { pub width: u32, pub height: u32, pub pixels: Vec<u8> }

/// 📊️ Raw output cursor and completion state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawOwnedProgress { pub pixels: usize, pub total: usize, pub done: bool }

/// 📦️ A caller-funded raw output and its original owned PSD source.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRawOwnedJob { source: PsdOwnedAdmission, pixels: Vec<u8>, total: usize, faulted: bool, transferred: bool, last_items: usize, last_copy: usize, last_capacity: usize }
impl PsdRawOwnedJob {
    /// 🎟️ Takes an already validated, unconsumed raw composite source without allocating.
    pub fn new(source: PsdOwnedAdmission) -> Result<Self, PsdOwnedAdmission> {
        let total = match source.raw.as_ref() { Some(raw) if raw.at == 0 && !source.cancelled => raw.pixels, _ => return Err(source) };
        Ok(Self { source, pixels: Vec::new(), total, faulted: false, transferred: false, last_items: 0, last_copy: 0, last_capacity: 0 })
    }
    /// 📎️ Borrows the same original encoded source.
    pub fn source_bytes(&self) -> &[u8] { self.source.bytes() }
    /// 📎️ Borrows private, potentially incomplete output.
    pub fn output(&self) -> &[u8] { &self.pixels }
    /// 📊️ Reports output progress without allocating.
    pub fn progress(&self) -> PsdRawOwnedProgress { PsdRawOwnedProgress { pixels: self.pixels.len() / 4, total: self.total, done: !self.faulted && !self.source.cancelled && !self.transferred && self.pixels.len() == self.total * 4 } }
    /// 📏️ Quotes the next allocation or one pixel of copy and depth.
    pub fn next_demand(&self) -> semio_framework_value::RetirementDemand {
        if self.faulted || self.source.cancelled || self.transferred || self.pixels.len() == self.total * 4 { return Default::default() }
        if self.pixels.capacity() == 0 { semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Vec<u8>>(), capacity_bytes: self.total * 4, depth: 1, ..Default::default() } }
        else { semio_framework_value::RetirementDemand { copy_bytes: 4, depth: 1, ..Default::default() } }
    }
    /// 🧾️ Reports the latest action's actual capacity and copy even on failure.
    pub fn last_turn_progress(&self) -> semio_framework_value::RetainedCloneProgress { semio_framework_value::RetainedCloneProgress { copied_items: self.last_items, copied_bytes: self.last_copy, retained_capacity_bytes: self.last_capacity, ..Default::default() } }
    /// ▶️ Advances only under the caller's original work and allocation authority.
    pub fn advance(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(PsdRawOwnedProgress, semio_framework_value::RetainedCloneProgress), PsdError> {
        use semio_framework_value::retained_clone::retained_clone_grant_admits;
        self.last_items = 0; self.last_copy = 0; self.last_capacity = 0;
        if self.source.cancelled { return Err(PsdError::Cancelled) }
        if self.faulted || self.transferred { return Err(PsdError::Malformed("the raw output owner")) }
        let demand = self.next_demand(); let grant = effect.grant();
        if self.progress().done || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units().unwrap_or(0) == 0 { return Ok((self.progress(), self.last_turn_progress())) }
        if self.pixels.capacity() == 0 {
            if effect.actual().is_some() { return Ok((self.progress(), self.last_turn_progress())) }
            if !effect.performed(1).map_err(|_| PsdError::Malformed("the raw output work receipt"))? { return Ok((self.progress(), self.last_turn_progress())) }
            self.last_items = 1; self.last_copy = demand.copy_bytes;
            if self.pixels.try_reserve_exact(demand.capacity_bytes).is_err() { self.faulted = true; return Err(PsdError::Limit { what: "raw output memory", requested: demand.capacity_bytes as u64, limit: 0 }) }
            self.last_capacity = self.pixels.capacity(); *effect.actual() = Some(self.last_capacity);
            if self.last_capacity > grant.maximum_capacity_bytes { self.faulted = true; return Err(PsdError::Limit { what: "raw output capacity", requested: self.last_capacity as u64, limit: grant.maximum_capacity_bytes as u64 }) }
        } else {
            let count = (self.total - self.pixels.len() / 4).min(grant.maximum_items).min(grant.maximum_copy_bytes / 4).min(effect.remaining_work_units().unwrap_or(0).min(256) as usize);
            if count == 0 { return Ok((self.progress(), self.last_turn_progress())) }
            if !effect.performed(count as u64).map_err(|_| PsdError::Malformed("the raw output work receipt"))? { return Ok((self.progress(), self.last_turn_progress())) }
            let mut chunk = [0_u8; 1024];
            let turn = match self.source.advance_raw_composite(&mut chunk[..count * 4], count) { Ok(turn) => turn, Err(failure) => { self.faulted = true; return Err(failure.error) } };
            self.pixels.extend_from_slice(&chunk[..turn.work * 4]); self.last_items = turn.work; self.last_copy = turn.work * 4;
        }
        Ok((self.progress(), self.last_turn_progress()))
    }
    /// 🛑️ Cancels without releasing either original allocation.
    pub fn cancel(&mut self) { self.source.cancel(); }
    /// 📤️ Transfers completed pixels only under the original movement grant.
    pub fn take_result(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(PsdRawImage, semio_framework_value::RetainedCloneProgress)>, PsdError> {
        if self.source.cancelled { return Err(PsdError::Cancelled) }
        if !self.progress().done { return Err(PsdError::Malformed("an incomplete raw composite")) }
        let copy = std::mem::size_of::<PsdRawImage>(); let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units().unwrap_or(0) == 0 { return Ok(None) }
        if !effect.performed(1).map_err(|_| PsdError::Malformed("the raw output work receipt"))? { return Ok(None) }
        let image = PsdRawImage { width: self.source.header.width, height: self.source.header.height, pixels: std::mem::take(&mut self.pixels) }; self.transferred = true;
        Ok(Some((image, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
    }
}

#[path = "🗜️rle/🦀️.rs"]
mod rle;
pub use rle::*;

#[path = "🗜️zip/🦀️.rs"]
mod zip;
pub use zip::*;

#[path = "🧱️layer/🦀️.rs"]
mod layer;
pub use layer::*;

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
