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

/// 📊️ Decoded sample bytes so far and in total.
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
}

/// 🪜️ A stepped read of one document.
pub struct PsdDecoder<'a> {
    document: PsdDocument,
    limits: PsdLimits,
    records: Vec<Record>,
    jobs: Vec<Job<'a>>,
    next: usize,
    running: Option<Running<'a>>,
    composite_planes: usize,
    notices: Vec<PsdNotice>,
    completed: u64,
    total: u64,
    blocks: usize,
    cancelled: bool,
}

/// 📥️ Reads a whole document, asking `keep_going` between turns of one mebibyte.
pub fn decode_psd(bytes: &[u8], limits: PsdLimits, keep_going: &mut dyn FnMut(PsdProgress) -> bool) -> Result<(PsdDocument, Vec<PsdNotice>), PsdError> {
    let mut decoder = PsdDecoder::new(bytes, limits)?;
    loop {
        let progress = decoder.step(1 << 20)?;
        if !keep_going(progress) {
            return Err(PsdError::Cancelled);
        }
        if progress.done {
            return decoder.finish();
        }
    }
}

impl<'a> PsdDecoder<'a> {
    /// 🔎️ Reads the structure and plans the channels.
    pub fn new(bytes: &'a [u8], limits: PsdLimits) -> Result<Self, PsdError> {
        if bytes.len() > limits.maximum_file_bytes {
            return Err(PsdError::Limit { what: "file bytes", requested: bytes.len() as u64, limit: limits.maximum_file_bytes as u64 });
        }
        if !bytes.starts_with(b"8BPS") {
            return Err(PsdError::NotPsd);
        }
        let mut file = Reader::new(bytes, "the header");
        file.take(4)?;
        let version = match file.u16()? {
            1 => PsdVersion::Psd,
            2 => PsdVersion::Psb,
            other => return Err(PsdError::UnsupportedVersion(other)),
        };
        file.take(6)?;
        let channels = file.u16()?;
        let height = file.u32()?;
        let width = file.u32()?;
        let depth = file.u16()?;
        let source_color_mode = match file.u16()? {
            1 => PsdColorMode::Grayscale,
            2 => PsdColorMode::Indexed,
            3 => PsdColorMode::Rgb,
            4 => PsdColorMode::Cmyk,
            other => return Err(PsdError::UnsupportedColorMode(other)),
        };
        if depth != 8 && depth != 16 || depth == 16 && source_color_mode == PsdColorMode::Indexed {
            return Err(PsdError::UnsupportedDepth(depth));
        }
        if !(1..=56).contains(&channels) || usize::from(channels) < source_color_mode.channels() {
            return Err(PsdError::Malformed("the channel count"));
        }
        let maximum = version.maximum_dimension().min(limits.maximum_dimension);
        for side in [width, height] {
            if side == 0 {
                return Err(PsdError::Malformed("the document size"));
            }
            if side > maximum {
                return Err(PsdError::Limit { what: "document side in pixels", requested: u64::from(side), limit: u64::from(maximum) });
            }
        }
        let document = PsdDocument { version, width, height, depth, color_mode: if source_color_mode == PsdColorMode::Grayscale { PsdColorMode::Grayscale } else { PsdColorMode::Rgb }, source_color_mode, ..PsdDocument::default() };
        let mut decoder = Self { document, limits, records: Vec::new(), jobs: Vec::new(), next: 0, running: None, composite_planes: usize::from(channels), notices: Vec::new(), completed: 0, total: 0, blocks: 0, cancelled: false };
        let wide = version == PsdVersion::Psb;
        decoder.document.color_mode_data = file.section(false, "the colour mode data")?.rest().to_vec();
        if source_color_mode == PsdColorMode::Indexed && decoder.document.color_mode_data.len() != 768 {
            return Err(PsdError::Malformed("the palette"));
        }
        decoder.resources(file.section(false, "the image resources")?)?;
        let mut section = file.section(wide, "the layer section")?;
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
        decoder.composite(file)?;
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

    fn resources(&mut self, mut section: Reader<'a>) -> Result<(), PsdError> {
        while section.left() > 0 {
            if self.document.resources.len() >= self.limits.maximum_blocks {
                return Err(PsdError::Limit { what: "image resources", requested: self.document.resources.len() as u64 + 1, limit: self.limits.maximum_blocks as u64 });
            }
            let signature = section.array::<4>()?;
            let id = section.u16()?;
            let length = usize::from(section.u8()?);
            let name = section.take(length)?.to_vec();
            section.take((length + 1) & 1)?;
            let size = section.length(false)?;
            let data = section.take(size)?.to_vec();
            section.take((size & 1).min(section.left()))?;
            self.document.resources.push(PsdResource { signature, id, name, data });
        }
        Ok(())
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
        let declared = info.i16()?;
        self.document.merged_alpha = declared < 0;
        let count = usize::from(declared.unsigned_abs());
        if count > self.limits.maximum_layers {
            return Err(PsdError::Limit { what: "layers", requested: count as u64, limit: self.limits.maximum_layers as u64 });
        }
        let wide = self.document.version == PsdVersion::Psb;
        let mut lengths = Vec::new();
        for _ in 0..count {
            let rect = info.rect()?;
            let channel_count = info.u16()?;
            if channel_count > 59 {
                return Err(PsdError::Malformed("a layer channel count"));
            }
            let mut channels = Vec::with_capacity(usize::from(channel_count));
            for _ in 0..channel_count {
                let id = info.i16()?;
                let length = if wide { info.u64()? } else { u64::from(info.u32()?) };
                if channels.iter().any(|(other, _)| *other == id) {
                    return Err(PsdError::Malformed("a duplicated layer channel"));
                }
                channels.push((id, length));
            }
            if &info.array::<4>()? != b"8BIM" {
                return Err(PsdError::Malformed("a layer record"));
            }
            let blend_key = info.array::<4>()?;
            let [opacity, clipping, flags, _] = info.array::<4>()?;
            let mut extra = info.section(false, "a layer record")?;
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
                        section = reader.u32()?;
                        if reader.left() >= 8 && &reader.array::<4>()? == b"8BIM" {
                            layer.blend = PsdBlend::from_key(reader.array()?);
                        }
                    }
                    _ => {
                        block.data = data.to_vec();
                        layer.blocks.push(block);
                    }
                }
            }
            layer.name = unicode.unwrap_or_else(|| {
                if !name.is_ascii() {
                    self.notices.push(PsdNotice { code: "psd.read.legacy-name", detail: String::from_utf8_lossy(name).into_owned() });
                }
                String::from_utf8_lossy(name).into_owned()
            });
            if let PsdBlend::Unknown(key) = layer.blend {
                self.notices.push(PsdNotice { code: "psd.read.unknown-blend", detail: format!("{}: {}", layer.name, String::from_utf8_lossy(&key)) });
            }
            self.records.push(Record { layer, section });
            lengths.push(channels);
        }
        let sample = self.document.sample_bytes();
        for (index, channels) in lengths.into_iter().enumerate() {
            for (id, length) in channels {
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
                let wide = self.document.version == PsdVersion::Psb;
                let mut counts = Reader::new(job.counts, "the row lengths");
                let mut sum = 0_u64;
                for _ in 0..job.rows {
                    let count = if wide { u64::from(counts.u32()?) } else { u64::from(counts.u16()?) };
                    if count.saturating_mul(64) < job.row_bytes as u64 {
                        return Err(PsdError::Malformed("a PackBits row"));
                    }
                    sum = sum.saturating_add(count);
                }
                if sum > job.data.len() as u64 {
                    return Err(PsdError::Truncated("channel data"));
                }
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
                for plane in 0..planes {
                    let counts = if compression == PsdCompression::Rle { &counts[plane * height * width..(plane + 1) * height * width] } else { &[][..] };
                    let length = if compression == PsdCompression::Rle {
                        counts.chunks_exact(width).map(|count| count.iter().fold(0_u64, |sum, byte| sum << 8 | u64::from(*byte))).sum::<u64>()
                    } else {
                        (row_bytes * height) as u64
                    };
                    let length = usize::try_from(length).ok().filter(|length| *length <= data.len()).ok_or(PsdError::Truncated("the composite image"))?;
                    self.push_job(Job { target: Target::Composite, compression, data: &data[..length], counts, row_bytes, rows: height })?;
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
        self.jobs.clear();
        self.records.clear();
    }

    /// 📊️ How far the read is.
    pub fn progress(&self) -> PsdProgress {
        PsdProgress { completed: self.completed, total: self.total, done: !self.cancelled && self.next == self.jobs.len() }
    }

    /// ▶️ Decodes about `budget` sample bytes or PackBits work units, admitting at least one unit.
    pub fn step(&mut self, budget: usize) -> Result<PsdProgress, PsdError> {
        if self.cancelled {
            return Err(PsdError::Cancelled);
        }
        let wide = self.document.version == PsdVersion::Psb;
        let sample = self.document.sample_bytes();
        let budget=budget.max(1);
        let mut spent = 0_usize;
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
            let mut rle_work = None;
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
                    rle_work = Some(work);
                    if row_done {
                        running.at += count;
                        running.row += 1;
                        running.packbits = None;
                    }
                    running.row == job.rows
                }
                PsdCompression::Zip | PsdCompression::ZipPrediction => match &mut running.zlib {
                    Some(zlib) => zlib.turn(&mut running.out, expected, (budget-spent).min(1 << 16))?,
                    None if job.compression == PsdCompression::ZipPrediction => true,
                    None => return Err(PsdError::Malformed("a zlib stream")),
                },
            }};
            let produced = running.out.len() - before;
            spent = spent.saturating_add(if prediction_pending || running.decoded { 0 } else { rle_work.unwrap_or_else(|| produced.max(1)) });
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
    pub fn finish(mut self) -> Result<(PsdDocument, Vec<PsdNotice>), PsdError> {
        if self.cancelled || self.next != self.jobs.len() {
            return Err(PsdError::Cancelled);
        }
        let mut stack: Vec<Vec<PsdLayer>> = vec![Vec::new()];
        for Record { mut layer, section } in std::mem::take(&mut self.records) {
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
        self.convert();
        Ok((self.document, self.notices))
    }

    fn convert(&mut self) {
        let document = &mut self.document;
        match document.source_color_mode {
            PsdColorMode::Cmyk => {
                let sample = document.sample_bytes();
                cmyk_planes(&mut document.composite, sample);
                for_each_layer(&mut document.layers, &mut |layer| {
                    let mut colour: Vec<Vec<u8>> = (0..4).filter_map(|id| layer.planes.iter().position(|plane| plane.id == id).map(|at| layer.planes.remove(at).data)).collect();
                    if colour.len() == 4 {
                        cmyk_planes(&mut colour, sample);
                    }
                    for (id, data) in colour.into_iter().enumerate() {
                        layer.planes.push(PsdPlane { id: id as i16, data });
                    }
                });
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

/// 🎨️ Inverted CMYK samples, as PSD stores them, become RGB: each colour is its plate times the black plate.
fn cmyk_planes(planes: &mut Vec<Vec<u8>>, sample: usize) {
    if planes.len() < 4 {
        return;
    }
    let black = planes.remove(3);
    for plane in planes.iter_mut().take(3) {
        for (value, key) in plane.chunks_exact_mut(sample).zip(black.chunks_exact(sample)) {
            if sample == 2 {
                let product = u64::from(u16::from_be_bytes([value[0], value[1]])) * u64::from(u16::from_be_bytes([key[0], key[1]]));
                value.copy_from_slice(&(((product + 32_767) / 65_535) as u16).to_be_bytes());
            } else {
                value[0] = ((u32::from(value[0]) * u32::from(key[0]) + 127) / 255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod prediction_step_tests {
    use super::*;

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
