//! 📥️ Bounded reading. [`PsdDecoder::new`] checks every declared size against the input and the limits without
//! allocating a single pixel; [`PsdDecoder::step`] then decodes the channels in caller-sized turns.

use crate::compression::{unpack_bits_chunk, unpredict_chunk, PackBitsCursor, ZlibTurns};
use crate::*;

/// 🚧️ What a reader is willing to spend.
#[derive(Clone, Copy, Debug)]
pub struct PsdLimits {
    pub maximum_file_bytes: usize,
    pub maximum_dimension: u32,
    pub maximum_decoded_bytes: u64,
    pub maximum_layers: usize,
    pub maximum_blocks: usize,
    pub maximum_group_depth: usize,
    /// 🩹️ Reads only the merged image, for documents whose layer data is damaged.
    pub composite_only: bool,
}

impl Default for PsdLimits {
    fn default() -> Self {
        Self { maximum_file_bytes: 1 << 30, maximum_dimension: 30_000, maximum_decoded_bytes: 1 << 29, maximum_layers: 8_192, maximum_blocks: 65_536, maximum_group_depth: 32, composite_only: false }
    }
}

/// 📊️ Resource and sample work completed so far and in total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdProgress {
    pub completed: u64,
    pub total: u64,
    pub done: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    context: &'static str,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8], context: &'static str) -> Self {
        Self { bytes, at: 0, context }
    }

    pub(crate) fn left(&self) -> usize {
        self.bytes.len() - self.at
    }

    pub(crate) fn rest(&self) -> &'a [u8] {
        &self.bytes[self.at..]
    }

    pub(crate) fn take(&mut self, count: usize) -> Result<&'a [u8], PsdError> {
        if count > self.left() {
            return Err(PsdError::Truncated(self.context));
        }
        let slice = &self.bytes[self.at..self.at + count];
        self.at += count;
        Ok(slice)
    }

    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], PsdError> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, PsdError> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn u16(&mut self) -> Result<u16, PsdError> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    pub(crate) fn i16(&mut self) -> Result<i16, PsdError> {
        Ok(i16::from_be_bytes(self.array()?))
    }

    pub(crate) fn u32(&mut self) -> Result<u32, PsdError> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    pub(crate) fn i32(&mut self) -> Result<i32, PsdError> {
        Ok(i32::from_be_bytes(self.array()?))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, PsdError> {
        Ok(u64::from_be_bytes(self.array()?))
    }

    /// 📏️ A length field, four bytes in PSD and eight where `wide`.
    pub(crate) fn length(&mut self, wide: bool) -> Result<usize, PsdError> {
        let value = if wide { self.u64()? } else { u64::from(self.u32()?) };
        usize::try_from(value).ok().filter(|value| *value <= self.left()).ok_or(PsdError::Truncated(self.context))
    }

    pub(crate) fn section(&mut self, wide: bool, context: &'static str) -> Result<Reader<'a>, PsdError> {
        let length = self.length(wide)?;
        Ok(Reader::new(self.take(length)?, context))
    }

    pub(crate) fn rect(&mut self) -> Result<PsdRect, PsdError> {
        Ok(PsdRect { top: self.i32()?, left: self.i32()?, bottom: self.i32()?, right: self.i32()? })
    }
}

/// 🔑️ Blocks whose length field has eight bytes in PSB.
pub(crate) const PSB_WIDE_KEYS: [&[u8; 4]; 13] = [b"LMsk", b"Lr16", b"Lr32", b"Layr", b"Mt16", b"Mt32", b"Mtrn", b"Alph", b"FMsk", b"lnk2", b"FEid", b"FXid", b"PxSD"];

fn signature(bytes: &[u8]) -> bool {
    bytes.starts_with(b"8BIM") || bytes.starts_with(b"8B64")
}

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Layer { layer: usize, plane: usize },
    Composite,
}

struct Job<'a> {
    target: Target,
    compression: PsdCompression,
    data: &'a [u8],
    counts: &'a [u8],
    row_bytes: usize,
    rows: usize,
}

impl Job<'_> {
    fn expected(&self) -> usize {
        self.row_bytes * self.rows
    }
}

pub(crate) fn raw_composite_extent(width: usize, height: usize, sample: usize, planes: usize, available: usize) -> Result<usize, PsdError> {
    let plane = width.checked_mul(height).and_then(|value| value.checked_mul(sample)).ok_or(PsdError::Malformed("the composite extent"))?;
    let total = plane.checked_mul(planes).ok_or(PsdError::Malformed("the composite extent"))?;
    if total > available { return Err(PsdError::Truncated("the composite image")) }
    Ok(plane)
}

/// 🧩️ Copies at most the admitted bytes into ordered composite planes.
pub(crate) fn split_composite_chunk(source:&[u8],plane_size:usize,planes:&mut Vec<Vec<u8>>,partial:&mut Vec<u8>,cursor:&mut usize,budget:usize)->Result<usize,PsdError> {
    if plane_size==0 || source.len()%plane_size!=0 || *cursor>source.len() || partial.len()!=*cursor%plane_size { return Err(PsdError::Malformed("composite plane boundaries")); }
    let mut copied=0;
    while copied<budget && *cursor<source.len() {
        let count=(plane_size-partial.len()).min(budget-copied);
        if partial.is_empty() && partial.capacity()<plane_size {
            partial.try_reserve_exact(plane_size).map_err(|_|PsdError::Limit{what:"memory",requested:plane_size as u64,limit:0})?;
        }
        if partial.len()+count==plane_size {
            planes.try_reserve(1).map_err(|_|PsdError::Limit{what:"memory",requested:plane_size as u64,limit:partial.len() as u64})?;
        }
        partial.extend_from_slice(&source[*cursor..*cursor+count]);
        *cursor+=count;
        copied+=count;
        if partial.len()==plane_size { planes.push(std::mem::take(partial)); }
    }
    Ok(copied)
}

struct Running<'a> {
    out: Vec<u8>,
    at: usize,
    row: usize,
    packbits: Option<PackBitsCursor>,
    predicted: usize,
    prediction_carry: u8,
    decoded: bool,
    split_at: usize,
    split_plane: Vec<u8>,
    zlib: Option<ZlibTurns<'a>>,
}

struct Record {
    layer: PsdLayer,
    section: u32,
    conflicting_dividers: bool,
}

#[path = "🌳️topology/🦀️.rs"]
mod topology;
pub use topology::*;

#[path = "📏️row-counts/🦀️.rs"]
mod row_counts;

#[path = "🧭️admission/🦀️.rs"]
mod admission;
pub use admission::*;

#[path = "🧾️resources/🦀️.rs"]
mod resources;
pub use resources::*;

#[path = "🧱️layer-record/🦀️.rs"]
mod layer_record;
pub use layer_record::*;

/// 🪜️ A stepped read of one document.
pub struct PsdDecoder<'a> {
    document: PsdDocument,
    limits: PsdLimits,
    records: Vec<Record>,
    jobs: Vec<Job<'a>>,
    next: usize,
    running: Option<Running<'a>>,
    resources: Option<resources::ResourceRead<'a>>,
    composite_planes: usize,
    notices: Vec<PsdNotice>,
    completed: u64,
    total: u64,
    blocks: usize,
    cancelled: bool,
}

/// 📥️ Reads a whole document, asking `keep_going` between turns of one mebibyte.
pub fn decode_psd(bytes: &[u8], limits: PsdLimits, keep_going: &mut dyn FnMut(PsdProgress) -> bool) -> Result<(PsdDocument, Vec<PsdNotice>), PsdError> {
    let mut admission = PsdAdmission::new(bytes, limits)?;
    let header = admission.header();
    let Some(PsdSection::Colour(colour)) = admission.next_section()? else { return Err(PsdError::Malformed("the colour mode data")) };
    if header.source_color_mode == PsdColorMode::Indexed && colour.len() != 768 { return Err(PsdError::Malformed("the palette")) }
    let Some(PsdSection::Resources(resources)) = admission.next_section()? else { return Err(PsdError::Malformed("the image resources")) };
    let mut planner = PsdResourcePlanner::new(resources, limits.maximum_blocks);
    loop {
        let turn = planner.advance(64);
        turn.result?;
        if turn.work != 0 && !keep_going(PsdProgress { completed: 0, total: 0, done: false }) { return Err(PsdError::Cancelled) }
        if turn.done { break }
    }
    let mut decoder = PsdDecoder::with_resource_plan(bytes, limits, Some(planner.into_plan()?))?;
    loop {
        let progress = decoder.step(1 << 20)?;
        if progress.done && decoder.document.source_color_mode == PsdColorMode::Cmyk {
            if !keep_going(PsdProgress { done: false, ..progress }) { return Err(PsdError::Cancelled) }
            let result = decoder.finish_with(&mut || keep_going(PsdProgress { done: false, ..progress }))?;
            if !keep_going(progress) { return Err(PsdError::Cancelled) }
            return Ok(result);
        }
        if !keep_going(progress) { return Err(PsdError::Cancelled) }
        if progress.done { return decoder.finish() }
    }
}

impl<'a> PsdDecoder<'a> {
    /// 🔎️ Reads the structure and plans the channels.
    pub fn new(bytes: &'a [u8], limits: PsdLimits) -> Result<Self, PsdError> {
        Self::with_resource_plan(bytes, limits, None)
    }

    fn with_resource_plan(bytes: &'a [u8], limits: PsdLimits, plan: Option<PsdResourcePlan<'a>>) -> Result<Self, PsdError> {
        let mut admission = PsdAdmission::new(bytes, limits)?;
        let PsdHeader { version, channels, width, height, depth, source_color_mode } = admission.header();
        let document = PsdDocument { version, width, height, depth, color_mode: if source_color_mode == PsdColorMode::Grayscale { PsdColorMode::Grayscale } else { PsdColorMode::Rgb }, source_color_mode, ..PsdDocument::default() };
        let mut decoder = Self { document, limits, records: Vec::new(), jobs: Vec::new(), next: 0, running: None, resources: None, composite_planes: usize::from(channels), notices: Vec::new(), completed: 0, total: 0, blocks: 0, cancelled: false };
        let wide = version == PsdVersion::Psb;
        let Some(PsdSection::Colour(colour)) = admission.next_section()? else { return Err(PsdError::Malformed("the colour mode data")) };
        decoder.document.color_mode_data = colour.to_vec();
        if source_color_mode == PsdColorMode::Indexed && decoder.document.color_mode_data.len() != 768 {
            return Err(PsdError::Malformed("the palette"));
        }
        let Some(PsdSection::Resources(resources)) = admission.next_section()? else { return Err(PsdError::Malformed("the image resources")) };
        let resource_plan = match plan {
            Some(plan) if plan.matches(resources, limits.maximum_blocks) => plan,
            Some(_) => return Err(PsdError::Malformed("the resource plan source")),
            None => PsdResourcePlan::new(resources, limits.maximum_blocks)?,
        };
        let Some(PsdSection::Layers(layers)) = admission.next_section()? else { return Err(PsdError::Malformed("the layer section")) };
        let mut section = Reader::new(layers, "the layer section");
        if section.left() > 0 && !limits.composite_only {
            let info = section.section(wide, "the layer info")?;
            if info.left() > 0 {
                decoder.layer_info(info)?;
            }
            if section.left() >= 4 {
                decoder.document.global_mask = section.section(false, "the global mask")?.rest().to_vec();
            }
            while section.left() >= 12 && signature(section.rest()) {
                let block = decoder.block(&mut section)?;
                if matches!(&block.0.key, b"Lr16" | b"Layr") && decoder.records.is_empty() && !block.1.is_empty() {
                    decoder.layer_info(Reader::new(block.1, "the layer info"))?;
                } else {
                    let mut kept = block.0;
                    kept.data = block.1.to_vec();
                    decoder.document.blocks.push(kept);
                }
            }
        }
        let Some(PsdSection::Composite(composite)) = admission.next_section()? else { return Err(PsdError::Malformed("the composite image")) };
        decoder.composite(Reader::new(composite, "the composite image"))?;
        if resource_plan.record_count() > 0 {
            decoder.charge(resource_plan.record_count() + resource_plan.name_bytes() + resource_plan.data_bytes(), 1, 1)?;
            decoder.resources = Some(resources::ResourceRead::new(&resource_plan));
        }
        Ok(decoder)
    }

    fn block<'b>(&mut self, reader: &mut Reader<'b>) -> Result<(PsdBlock, &'b [u8]), PsdError> {
        self.blocks += 1;
        if self.blocks > self.limits.maximum_blocks {
            return Err(PsdError::Limit { what: "additional blocks", requested: self.blocks as u64, limit: self.limits.maximum_blocks as u64 });
        }
        let signature_bytes = reader.array::<4>()?;
        if !signature(&signature_bytes) {
            return Err(PsdError::Malformed("an additional block"));
        }
        let key = reader.array::<4>()?;
        let wide = self.document.version == PsdVersion::Psb && PSB_WIDE_KEYS.contains(&&key);
        let length = reader.length(wide)?;
        let data = reader.take(length)?;
        let padding = (0..4).find(|skip| reader.rest().get(*skip..).is_some_and(signature)).unwrap_or_else(|| if reader.left() < 4 { reader.left() } else { length & 1 });
        reader.take(padding)?;
        Ok((PsdBlock { signature: signature_bytes, key, data: Vec::new() }, data))
    }

    fn charge(&mut self, row_bytes: usize, rows: usize, copies: u64) -> Result<(), PsdError> {
        let bytes = (row_bytes as u64).checked_mul(rows as u64).and_then(|bytes| bytes.checked_mul(copies)).and_then(|bytes| bytes.checked_add(self.total));
        match bytes {
            Some(total) if total <= self.limits.maximum_decoded_bytes => {
                self.total = total;
                Ok(())
            }
            other => Err(PsdError::Limit { what: "decoded bytes", requested: other.unwrap_or(u64::MAX), limit: self.limits.maximum_decoded_bytes }),
        }
    }

    fn layer_info(&mut self, mut info: Reader<'a>) -> Result<(), PsdError> {
        let (count, merged_alpha) = layer_record::read_info_header(&mut info, self.limits.maximum_layers)?;
        self.document.merged_alpha = merged_alpha;
        let wide = self.document.version == PsdVersion::Psb;
        let mut lengths = Vec::new();
        for _ in 0..count {
            let record = layer_record::read(&mut info, self.document.version)?;
            let PsdLayerRecordRef { rect, blend_key, opacity, clipping, flags, extra, channel_table: channels } = record;
            let mut extra = Reader::new(extra, "a layer record");
            let mut layer = PsdLayer { rect, blend: PsdBlend::from_key(blend_key), opacity, clipping: clipping != 0, flags, ..PsdLayer::default() };
            let mut mask = extra.section(false, "a layer mask")?;
            if mask.left() >= 18 {
                let rect = mask.rect()?;
                let default_color = mask.u8()?;
                let flags = mask.u8()?;
                layer.mask = Some(PsdMask { rect, default_color, flags, parameters: mask.rest().to_vec() });
            }
            layer.blending_ranges = extra.section(false, "the blending ranges")?.rest().to_vec();
            let length = usize::from(extra.u8()?);
            let name = extra.take(length)?;
            extra.take(((4 - (length + 1) % 4) % 4).min(extra.left()))?;
            let mut unicode = None;
            let mut section = 0;
            let mut divider_section = None;
            let mut divider_blend = None;
            let mut conflicting_dividers = false;
            while extra.left() >= 12 && signature(extra.rest()) {
                let (mut block, data) = self.block(&mut extra)?;
                match &block.key {
                    b"luni" => {
                        let mut reader = Reader::new(data, "a layer name");
                        let units = reader.u32()? as usize;
                        let text = reader.take(units.checked_mul(2).ok_or(PsdError::Malformed("a layer name"))?)?;
                        let units = text.chunks_exact(2).map(|pair| u16::from_be_bytes([pair[0], pair[1]]));
                        unicode = Some(char::decode_utf16(units).map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER)).take_while(|character| *character != '\0').collect::<String>());
                    }
                    b"lsct" | b"lsdk" => {
                        let mut reader = Reader::new(data, "a section divider");
                        let next_section = reader.u32()?;
                        conflicting_dividers |= divider_section.is_some_and(|previous| previous != next_section);
                        divider_section = Some(next_section);
                        section = next_section;
                        if reader.left() >= 8 && &reader.array::<4>()? == b"8BIM" {
                            let next_blend = reader.array()?;
                            conflicting_dividers |= divider_blend.is_some_and(|previous| previous != next_blend);
                            divider_blend = Some(next_blend);
                            layer.blend = PsdBlend::from_key(next_blend);
                        }
                    }
                    _ => {
                        block.data = data.to_vec();
                        layer.blocks.push(block);
                    }
                }
            }
            if self.document.source_color_mode == PsdColorMode::Cmyk && !matches!(section, 1..=3) {
                let colour_plates = channels.iter().filter(|(id, _)| (0..4).contains(id)).count();
                if (1..4).contains(&colour_plates) {
                    return Err(PsdError::IncompleteCmykLayer);
                }
            }
            layer.name = unicode.unwrap_or_else(|| {
                if !name.is_ascii() {
                    self.notices.push(PsdNotice { code: "psd.read.legacy-name", detail: String::from_utf8_lossy(name).into_owned() });
                }
                String::from_utf8_lossy(name).into_owned()
            });
            if conflicting_dividers {
                self.notices.push(PsdNotice { code: "psd.read.conflicting-section-dividers", detail: layer.name.clone() });
            }
            if let PsdBlend::Unknown(key) = layer.blend {
                self.notices.push(PsdNotice { code: "psd.read.unknown-blend", detail: format!("{}: {}", layer.name, String::from_utf8_lossy(&key)) });
            }
            self.records.push(Record { layer, section, conflicting_dividers });
            lengths.push(channels);
        }
        let sample = self.document.sample_bytes();
        for (index, channels) in lengths.into_iter().enumerate() {
            for (id, length) in channels.iter() {
                let length = usize::try_from(length).ok().filter(|length| *length <= info.left()).ok_or(PsdError::Truncated("a layer channel"))?;
                let mut channel = Reader::new(info.take(length)?, "a layer channel");
                let layer = &self.records[index].layer;
                let rect = match id {
                    -2 => layer.mask.as_ref().map(|mask| mask.rect),
                    -3 => layer.mask.as_ref().and_then(PsdMask::real_rect),
                    _ => Some(layer.rect),
                }
                .ok_or(PsdError::Malformed("a mask channel without a mask"))?;
                let (width, height) = (rect.width(), rect.height());
                let maximum = self.document.version.maximum_dimension() as usize;
                if width > maximum || height > maximum {
                    return Err(PsdError::Limit { what: "layer side in pixels", requested: width.max(height) as u64, limit: maximum as u64 });
                }
                let compression = if length >= 2 { PsdCompression::from_code(channel.u16()?)? } else { PsdCompression::Raw };
                let rows = if width == 0 { 0 } else { height };
                let counts = if compression == PsdCompression::Rle { channel.take(rows * if wide { 4 } else { 2 })? } else { &[][..] };
                let copies = if self.document.source_color_mode == PsdColorMode::Indexed && id == 0 { 4 } else { 1 };
                self.charge(width * sample, rows, copies)?;
                let target = Target::Layer { layer: index, plane: self.records[index].layer.planes.len() };
                self.records[index].layer.planes.push(PsdPlane { id, data: Vec::new() });
                self.push_job(Job { target, compression, data: channel.rest(), counts, row_bytes: width * sample, rows })?;
            }
        }
        Ok(())
    }

    fn push_job(&mut self, job: Job<'a>) -> Result<(), PsdError> {
        match job.compression {
            PsdCompression::Raw if job.data.len() < job.expected() => return Err(PsdError::Truncated("channel data")),
            PsdCompression::Rle => {
                row_counts::RowExtent::read(self.document.version, job.counts, job.rows, job.row_bytes)?.validate(job.data.len(), false)?;
            }
            _ => {}
        }
        self.jobs.push(job);
        Ok(())
    }

    fn composite(&mut self, mut file: Reader<'a>) -> Result<(), PsdError> {
        file.context = "the composite image";
        let compression = PsdCompression::from_code(file.u16()?)?;
        let sample = self.document.sample_bytes();
        let planes = self.composite_planes;
        let (row_bytes, height) = (self.document.width as usize * sample, self.document.height as usize);
        let extra = if self.document.source_color_mode == PsdColorMode::Indexed { 3 } else { 0 };
        self.charge(row_bytes, height, (planes + extra) as u64)?;
        match compression {
            PsdCompression::Raw | PsdCompression::Rle => {
                let width = if self.document.version == PsdVersion::Psb { 4 } else { 2 };
                let counts = if compression == PsdCompression::Rle { file.take(planes * height * width)? } else { &[][..] };
                let mut data = file.rest();
                if compression == PsdCompression::Raw { raw_composite_extent(self.document.width as usize, height, sample, planes, data.len())?; }
                for plane in 0..planes {
                    let counts = if compression == PsdCompression::Rle { &counts[plane * height * width..(plane + 1) * height * width] } else { &[][..] };
                    let length = if compression == PsdCompression::Rle {
                        row_counts::RowExtent::read(self.document.version, counts, height, row_bytes)?.validate(data.len(), true)?
                    } else {
                        let length = row_bytes * height;
                        if length > data.len() { return Err(PsdError::Truncated("the composite image")) }
                        length
                    };
                    let job = Job { target: Target::Composite, compression, data: &data[..length], counts, row_bytes, rows: height };
                    if compression == PsdCompression::Rle { self.jobs.push(job) } else { self.push_job(job)? }
                    data = &data[length..];
                }
            }
            PsdCompression::Zip | PsdCompression::ZipPrediction => {
                self.push_job(Job { target: Target::Composite, compression, data: file.rest(), counts: &[], row_bytes, rows: height * planes })?;
            }
        }
        Ok(())
    }

    /// 🛑️ Ends the read; later steps refuse.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.running = None;
        self.resources = None;
        self.document.resources = Vec::new();
        self.jobs.clear();
        self.records.clear();
    }

    /// 📏️ Logical request of the next resource-copy turn; not an allocation or retirement receipt.
    pub fn resource_turn_demand(&self, budget: usize) -> Result<Option<PsdResourceTurnDemand>, PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }
        match &self.resources { Some(resources) => resources.next_demand(&self.document.resources, budget), None => Ok(None) }
    }

    /// 📊️ How far the read is.
    pub fn progress(&self) -> PsdProgress {
        PsdProgress { completed: self.completed, total: self.total, done: !self.cancelled && self.resources.is_none() && self.next == self.jobs.len() }
    }

    /// ▶️ Decodes up to `budget` resource bytes, sample bytes or PackBits work units; zero is inert.
    pub fn step(&mut self, budget: usize) -> Result<PsdProgress, PsdError> {
        if self.cancelled {
            return Err(PsdError::Cancelled);
        }
        if budget == 0 { return Ok(self.progress()); }
        let wide = self.document.version == PsdVersion::Psb;
        let sample = self.document.sample_bytes();
        let mut spent = 0_usize;
        while spent < budget {
            let Some(resources) = &mut self.resources else { break };
            let copied = resources.copy(&mut self.document.resources, budget - spent)?;
            spent += copied;
            self.completed += copied as u64;
            if resources.done() { self.resources = None; }
        }
        while spent < budget && self.next < self.jobs.len() {
            let job = &self.jobs[self.next];
            let expected = job.expected();
            let running = match &mut self.running {
                Some(running) => running,
                None => {
                    let zlib = if expected > 0 && matches!(job.compression, PsdCompression::Zip | PsdCompression::ZipPrediction) { Some(ZlibTurns::new(job.data)?) } else { None };
                    self.running.insert(Running { out: Vec::new(), at: 0, row: 0, packbits: None, predicted: 0, prediction_carry: 0, decoded: false, split_at: 0, split_plane: Vec::new(), zlib })
                }
            };
            let before = running.out.len();
            let prediction_pending = expected > 0 && job.compression == PsdCompression::ZipPrediction && running.zlib.is_none() && !running.decoded;
            let mut codec_work = None;
            let mut done = if running.decoded { true } else { match job.compression {
                _ if expected == 0 => true,
                PsdCompression::Raw => {
                    let take = (expected - before).min(budget-spent);
                    running.out.try_reserve(take).map_err(|_| PsdError::Limit { what: "memory", requested: expected as u64, limit: before as u64 })?;
                    running.out.extend_from_slice(&job.data[before..before + take]);
                    running.out.len() == expected
                }
                PsdCompression::Rle => {
                    let size = if wide { 4 } else { 2 };
                    let count = job.counts[running.row * size..(running.row + 1) * size].iter().fold(0_usize, |sum, byte| sum << 8 | usize::from(*byte));
                    if running.packbits.is_none() {
                        running.out.try_reserve(job.row_bytes).map_err(|_| PsdError::Limit { what: "memory", requested: expected as u64, limit: before as u64 })?;
                        running.packbits = Some(PackBitsCursor::at_output(running.out.len()));
                    }
                    let (work, row_done) = unpack_bits_chunk(&job.data[running.at..running.at + count], job.row_bytes, &mut running.out, running.packbits.as_mut().unwrap(), budget - spent)?;
                    codec_work = Some(work);
                    if row_done {
                        running.at += count;
                        running.row += 1;
                        running.packbits = None;
                    }
                    running.row == job.rows
                }
                PsdCompression::Zip | PsdCompression::ZipPrediction => match &mut running.zlib {
                    Some(zlib) => { let (work, done) = zlib.turn(&mut running.out, expected, (budget-spent).min(1 << 16))?; codec_work = Some(work); done },
                    None if job.compression == PsdCompression::ZipPrediction => true,
                    None => return Err(PsdError::Malformed("a zlib stream")),
                },
            }};
            let produced = running.out.len() - before;
            spent = spent.saturating_add(if prediction_pending || running.decoded { 0 } else { codec_work.unwrap_or_else(|| produced.max(1)) });
            self.completed += produced as u64;
            if done && !running.decoded && job.compression == PsdCompression::ZipPrediction {
                running.zlib = None;
                let available=budget.saturating_sub(spent);
                let corrected = unpredict_chunk(&mut running.out, job.row_bytes, sample, &mut running.predicted, &mut running.prediction_carry, available);
                if available > 0 && corrected == 0 && running.predicted < running.out.len() { return Err(PsdError::Malformed("a prediction row")); }
                spent = spent.saturating_add(corrected);
                done = running.predicted == running.out.len();
            }
            if done && job.target == Target::Composite {
                let plane_size=job.row_bytes*self.document.height as usize;
                if running.out.len()!=plane_size {
                    running.decoded=true;
                    let copied=split_composite_chunk(&running.out,plane_size,&mut self.document.composite,&mut running.split_plane,&mut running.split_at,budget.saturating_sub(spent))?;
                    spent=spent.saturating_add(copied);
                    done=running.split_at==running.out.len();
                }
            }
            if done {
                let out = self.running.take().map(|running| running.out).unwrap_or_default();
                match job.target {
                    Target::Layer { layer, plane } => self.records[layer].layer.planes[plane].data = out,
                    Target::Composite if out.len() == job.row_bytes * self.document.height as usize => self.document.composite.push(out),
                    Target::Composite => {}
                }
                self.next += 1;
            }
        }
        Ok(self.progress())
    }

    /// 🏁️ The document, once every step is done.
    pub fn finish(self) -> Result<(PsdDocument, Vec<PsdNotice>), PsdError> {
        self.finish_with(&mut || true)
    }

    fn finish_with(mut self, keep_going: &mut dyn FnMut() -> bool) -> Result<(PsdDocument, Vec<PsdNotice>), PsdError> {
        if !self.progress().done {
            return Err(PsdError::Cancelled);
        }
        let mut stack: Vec<Vec<PsdLayer>> = vec![Vec::new()];
        for Record { mut layer, section, .. } in std::mem::take(&mut self.records) {
            match section {
                3 => {
                    if stack.len() > self.limits.maximum_group_depth {
                        return Err(PsdError::Limit { what: "group depth", requested: stack.len() as u64, limit: self.limits.maximum_group_depth as u64 });
                    }
                    stack.push(Vec::new());
                    continue;
                }
                1 | 2 => {
                    let children = if stack.len() > 1 {
                        stack.pop().unwrap_or_default()
                    } else {
                        self.notices.push(PsdNotice { code: "psd.read.unbalanced-group", detail: layer.name.clone() });
                        Vec::new()
                    };
                    layer.planes.retain(|plane| plane.id < -1);
                    layer.group = Some(PsdGroup { open: section == 1, children });
                }
                _ => {}
            }
            if let Some(siblings) = stack.last_mut() {
                siblings.push(layer);
            }
        }
        while stack.len() > 1 {
            self.notices.push(PsdNotice { code: "psd.read.unbalanced-group", detail: String::new() });
            let open = stack.pop().unwrap_or_default();
            if let Some(siblings) = stack.last_mut() {
                siblings.extend(open);
            }
        }
        self.document.layers = stack.pop().unwrap_or_default();
        self.convert(keep_going)?;
        Ok((self.document, self.notices))
    }

    fn convert(&mut self, keep_going: &mut dyn FnMut() -> bool) -> Result<(), PsdError> {
        let document = &mut self.document;
        match document.source_color_mode {
            PsdColorMode::Cmyk => {
                let sample = document.sample_bytes();
                cmyk_planes_with(&mut document.composite, sample, 4096, keep_going)?;
                try_for_each_layer(&mut document.layers, &mut |layer| {
                    let mut colour: Vec<Vec<u8>> = (0..4).filter_map(|id| layer.planes.iter().position(|plane| plane.id == id).map(|at| layer.planes.remove(at).data)).collect();
                    if colour.len() == 4 {
                        cmyk_planes_with(&mut colour, sample, 4096, keep_going)?;
                    }
                    for (id, data) in colour.into_iter().enumerate() {
                        layer.planes.push(PsdPlane { id: id as i16, data });
                    }
                    Ok(())
                })?;
                self.notices.push(PsdNotice { code: "psd.read.cmyk-converted", detail: String::new() });
            }
            PsdColorMode::Indexed => {
                let palette = std::mem::take(&mut document.color_mode_data);
                let transparent = document.resource(1047).filter(|data| data.len() >= 2).map(|data| u16::from_be_bytes([data[0], data[1]]));
                let lookup = |indices: &[u8], channel: usize| indices.iter().map(|index| palette[channel * 256 + usize::from(*index)]).collect::<Vec<u8>>();
                if !document.composite.is_empty() {
                    let indices = document.composite.remove(0);
                    let alpha = transparent.filter(|index| *index < 256).map(|index| indices.iter().map(|value| if u16::from(*value) == index { 0 } else { 255 }).collect::<Vec<u8>>());
                    for (at, plane) in (0..3).map(|channel| lookup(&indices, channel)).chain(alpha).enumerate() {
                        document.composite.insert(at, plane);
                    }
                }
                for_each_layer(&mut document.layers, &mut |layer| {
                    if let Some(at) = layer.planes.iter().position(|plane| plane.id == 0) {
                        let indices = layer.planes.remove(at).data;
                        for channel in 0..3 {
                            layer.planes.push(PsdPlane { id: channel as i16, data: lookup(&indices, channel) });
                        }
                    }
                });
                document.resources.retain(|resource| resource.id != 1047);
                self.notices.push(PsdNotice { code: "psd.read.indexed-converted", detail: String::new() });
            }
            PsdColorMode::Grayscale | PsdColorMode::Rgb => {}
        }
        Ok(())
    }
}

fn for_each_layer(layers: &mut [PsdLayer], visit: &mut dyn FnMut(&mut PsdLayer)) {
    for layer in layers {
        match &mut layer.group {
            Some(group) => for_each_layer(&mut group.children, visit),
            None => visit(layer),
        }
    }
}

fn try_for_each_layer(layers: &mut [PsdLayer], visit: &mut dyn FnMut(&mut PsdLayer) -> Result<(), PsdError>) -> Result<(), PsdError> {
    for layer in layers {
        match &mut layer.group {
            Some(group) => try_for_each_layer(&mut group.children, visit)?,
            None => visit(layer)?,
        }
    }
    Ok(())
}

/// 🎨️ Inverted CMYK samples, as PSD stores them, become RGB: each colour is its plate times the black plate.
fn cmyk_planes_with(planes: &mut Vec<Vec<u8>>, sample: usize, budget: usize, keep_going: &mut dyn FnMut() -> bool) -> Result<(), PsdError> {
    let chunk = sample.checked_mul(budget).filter(|_| (sample == 1 || sample == 2) && budget != 0).ok_or(PsdError::Malformed("the CMYK conversion budget"))?;
    if planes.len() < 4 {
        return Ok(());
    }
    let black = planes.remove(3);
    for plane in planes.iter_mut().take(3) {
        for (values, keys) in plane.chunks_mut(chunk).zip(black.chunks(chunk)) {
            if !keep_going() { return Err(PsdError::Cancelled) }
            for (value, key) in values.chunks_exact_mut(sample).zip(keys.chunks_exact(sample)) {
                if sample == 2 {
                    let product = u64::from(u16::from_be_bytes([value[0], value[1]])) * u64::from(u16::from_be_bytes([key[0], key[1]]));
                    value.copy_from_slice(&(((product + 32_767) / 65_535) as u16).to_be_bytes());
                } else {
                    value[0] = ((u32::from(value[0]) * u32::from(key[0]) + 127) / 255) as u8;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod prediction_step_tests {
    use super::*;

    #[test]
    fn cmyk_finish_checks_each_bounded_chunk_and_can_cancel() {
        for line in include_str!("../🧪️tests/🧫️fixtures/cmyk-finish-chunks.txt").lines() {
            let f: Vec<_> = line.split('|').collect();
            let sample: usize = f[0].parse().unwrap();
            let parse = |s: &str| s.split(',').map(|part| part.as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect::<Vec<_>>()).collect::<Vec<_>>();
            let mut planes = parse(f[1]); planes.push(vec![42]);
            let mut calls = 0_usize;
            cmyk_planes_with(&mut planes, sample, f[3].parse().unwrap(), &mut || { calls += 1; true }).unwrap();
            let mut expected = parse(f[2]); expected.push(vec![42]);
            assert_eq!(planes, expected); assert_eq!(calls, f[4].parse::<usize>().unwrap());
            let mut planes = parse(f[1]); let mut calls = 0;
            assert_eq!(cmyk_planes_with(&mut planes, sample, f[3].parse().unwrap(), &mut || { calls += 1; calls < 2 }), Err(PsdError::Cancelled));
            assert_eq!(calls, 2);
        }
    }

    #[test]
    fn batch_decode_can_cancel_during_cmyk_finish() {
        let width = 5000_u32;
        let mut bytes = b"8BPS".to_vec();
        bytes.extend_from_slice(&1_u16.to_be_bytes()); bytes.extend_from_slice(&[0; 6]);
        bytes.extend_from_slice(&4_u16.to_be_bytes()); bytes.extend_from_slice(&1_u32.to_be_bytes()); bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&8_u16.to_be_bytes()); bytes.extend_from_slice(&4_u16.to_be_bytes());
        bytes.extend_from_slice(&[0; 12]); bytes.extend_from_slice(&0_u16.to_be_bytes());
        bytes.extend(std::iter::repeat_n(128, width as usize * 4));
        let mut finishing = 0;
        let result = decode_psd(&bytes, PsdLimits::default(), &mut |progress| {
            if progress.total > 0 && progress.completed == progress.total && !progress.done { finishing += 1; }
            finishing < 2
        });
        assert!(matches!(result, Err(PsdError::Cancelled))); assert_eq!(finishing, 2);
        let mut observed = Vec::new();
        let (document, notices) = decode_psd(&bytes, PsdLimits::default(), &mut |progress| { observed.push(progress); true }).unwrap();
        assert_eq!(document.composite, vec![vec![64; width as usize]; 3]);
        assert!(notices.iter().any(|notice| notice.code == "psd.read.cmyk-converted"));
        assert!(observed.len() > 2 && observed.last().unwrap().done);
        assert!(observed[..observed.len()-1].iter().all(|progress| !progress.done));
    }

    #[test]
    fn zero_budget_does_not_start_or_advance_channel_work() {
        let bytes = include_bytes!("../🧪️tests/🧫️fixtures/rgb8-rle-groups.psd");
        let mut decoder = PsdDecoder::new(bytes, PsdLimits::default()).unwrap();
        let before = decoder.progress();
        assert_eq!(decoder.step(0).unwrap(), before);
        assert!(decoder.running.is_none()); assert_eq!(decoder.next, 0);
        decoder.step(1).unwrap();
        let before = decoder.progress(); let next = decoder.next;
        let running = decoder.running.as_ref().map(|r| (r.out.len(),r.at,r.row));
        assert_eq!(decoder.step(0).unwrap(), before);
        assert_eq!(decoder.next, next); assert_eq!(decoder.running.as_ref().map(|r| (r.out.len(),r.at,r.row)), running);
        decoder.cancel(); assert_eq!(decoder.step(0).unwrap_err(), PsdError::Cancelled);
    }


    #[test]
    fn rle_rows_yield_and_cancel_between_bytes() {
        let bytes=include_bytes!("../🧪️tests/🧫️fixtures/rgb8-rle-groups.psd");
        let expected=decode_psd(bytes,PsdLimits::default(),&mut |_|true).unwrap();
        let mut decoder=PsdDecoder::new(bytes,PsdLimits::default()).unwrap();
        let mut partial=false;
        let mut turns=0;
        loop {
            let before=decoder.progress().completed;
            let progress=decoder.step(1).unwrap();
            assert!(progress.completed-before<=1);
            if decoder.running.as_ref().is_some_and(|r|r.packbits.is_some() && !r.out.is_empty()) { partial=true; }
            turns+=1;
            assert!(turns<100_000);
            if progress.done { break; }
        }
        assert!(partial);
        assert_eq!(decoder.finish().unwrap(),expected);
        let mut decoder=PsdDecoder::new(bytes,PsdLimits::default()).unwrap();
        while !decoder.running.as_ref().is_some_and(|r|r.packbits.is_some() && !r.out.is_empty()) { assert!(!decoder.step(1).unwrap().done); }
        decoder.cancel();
        assert!(!decoder.progress().done);
        assert_eq!(decoder.step(1).unwrap_err(),PsdError::Cancelled);
        assert_eq!(decoder.finish().unwrap_err(),PsdError::Cancelled);
    }

    #[test]
    fn zip_prediction_respects_one_byte_steps() {
        let bytes=include_bytes!("../🧪️tests/🧫️fixtures/rgb16-zip-prediction.psd");
        let mut decoder=PsdDecoder::new(bytes,PsdLimits::default()).unwrap();
        let mut pending=0;
        loop {
            let before=decoder.running.as_ref().and_then(|running|(running.zlib.is_none() && !running.decoded).then_some((decoder.next,running.predicted)));
            let progress=decoder.step(1).unwrap();
            if let Some((job,offset))=before {
                pending+=1;
                if decoder.next==job {
                    let after=decoder.running.as_ref().unwrap().predicted;
                    assert_eq!(after,offset+1);
                }
            }
            if progress.done { break; }
        }
        assert!(pending>0);
        assert_eq!(decoder.finish().unwrap(),decode_psd(bytes,PsdLimits::default(),&mut |_|true).unwrap());
    }
    #[test]
    fn zip_composite_splits_in_byte_sized_turns() {
        let fixtures:&[&[u8]]=&[include_bytes!("../🧪️tests/🧫️fixtures/rgb16-zip-prediction.psd"),include_bytes!("../🧪️tests/🧫️fixtures/psb-rgb16-zip-composite.psb")];
        for bytes in fixtures {
            let expected=decode_psd(bytes,PsdLimits::default(),&mut |_|true).unwrap();
            let mut decoder=PsdDecoder::new(bytes,PsdLimits::default()).unwrap();
            let mut pending=0;
            loop {
                let before=decoder.running.as_ref().and_then(|running|running.decoded.then_some((decoder.next,running.split_at)));
                let progress=decoder.step(1).unwrap();
                if let Some((job,offset))=before {
                    pending+=1;
                    if decoder.next==job { assert_eq!(decoder.running.as_ref().unwrap().split_at,offset+1); }
                }
                if progress.done { break; }
            }
            assert!(pending>0);
            assert_eq!(decoder.finish().unwrap(),expected);
        }
    }

    #[test]
    fn cancellation_during_composite_split_cannot_finish() {
        let bytes=include_bytes!("../🧪️tests/🧫️fixtures/rgb16-zip-prediction.psd");
        let mut decoder=PsdDecoder::new(bytes,PsdLimits::default()).unwrap();
        loop {
            assert!(!decoder.step(1).unwrap().done);
            if decoder.running.as_ref().is_some_and(|running|running.decoded && running.split_at>0 && running.split_at<running.out.len()) { break; }
        }
        decoder.cancel();
        decoder.cancel();
        assert!(!decoder.progress().done);
        assert_eq!(decoder.step(1).unwrap_err(),PsdError::Cancelled);
        assert_eq!(decoder.finish().unwrap_err(),PsdError::Cancelled);
    }

}
