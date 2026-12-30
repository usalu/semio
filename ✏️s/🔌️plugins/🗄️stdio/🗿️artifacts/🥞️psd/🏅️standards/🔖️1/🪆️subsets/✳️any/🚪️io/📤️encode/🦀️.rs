//! 📤️ Writing. The caller's callback is asked after every row and while ZIP compresses, so a write can be cancelled.

use crate::compression::{pack_bits, predict, zlib};
use crate::decode::PSB_WIDE_KEYS;
use crate::*;

/// 🎛️ How channels and the composite are stored.
#[derive(Clone, Copy, Debug, Default)]
pub struct PsdEncodeOptions {
    pub layers: PsdCompression,
    pub composite: PsdCompression,
}

struct Writer<'c> {
    out: Vec<u8>,
    version: PsdVersion,
    sample: usize,
    completed: u64,
    total: u64,
    keep_going: &'c mut dyn FnMut(PsdProgress) -> bool,
}

impl Writer<'_> {
    fn u16(&mut self, value: u16) {
        self.out.extend_from_slice(&value.to_be_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.out.extend_from_slice(&value.to_be_bytes());
    }

    fn check(&mut self, advanced: usize) -> Result<(), PsdError> {
        self.completed += advanced as u64;
        if (self.keep_going)(PsdProgress { completed: self.completed.min(self.total), total: self.total, done: false }) { Ok(()) } else { Err(PsdError::Cancelled) }
    }

    /// 📏️ Reserves a length field, writes the body, then fills the field with the body size padded to `align`.
    fn sized(&mut self, wide: bool, align: usize, body: impl FnOnce(&mut Self) -> Result<(), PsdError>) -> Result<(), PsdError> {
        let at = self.out.len();
        self.out.resize(at + if wide { 8 } else { 4 }, 0);
        let start = self.out.len();
        body(self)?;
        while (self.out.len() - start) % align != 0 {
            self.out.push(0);
        }
        self.patch(at, wide, self.out.len() - start)
    }

    fn patch(&mut self, at: usize, wide: bool, length: usize) -> Result<(), PsdError> {
        if wide {
            self.out[at..at + 8].copy_from_slice(&(length as u64).to_be_bytes());
        } else {
            let value = u32::try_from(length).map_err(|_| PsdError::Limit { what: "section bytes (use PSB)", requested: length as u64, limit: u64::from(u32::MAX) })?;
            self.out[at..at + 4].copy_from_slice(&value.to_be_bytes());
        }
        Ok(())
    }

    fn block(&mut self, block: &PsdBlock, align: usize) -> Result<(), PsdError> {
        self.out.extend_from_slice(&block.signature);
        self.out.extend_from_slice(&block.key);
        let wide = self.version == PsdVersion::Psb && PSB_WIDE_KEYS.contains(&&block.key);
        let at = self.out.len();
        self.out.resize(at + if wide { 8 } else { 4 }, 0);
        self.out.extend_from_slice(&block.data);
        self.patch(at, wide, block.data.len())?;
        for _ in 0..(align - block.data.len() % align) % align {
            self.out.push(0);
        }
        Ok(())
    }

    /// 🗜️ Row lengths (empty unless PackBits) and data of `rows` rows of `row_bytes`.
    fn channel(&mut self, data: &[u8], row_bytes: usize, compression: PsdCompression) -> Result<(Vec<u8>, Vec<u8>), PsdError> {
        let mut counts = Vec::new();
        let mut packed = Vec::new();
        if data.is_empty() {
            return Ok((counts, packed));
        }
        let mut predicted = Vec::new();
        for row in data.chunks(row_bytes) {
            match compression {
                PsdCompression::Raw => packed.extend_from_slice(row),
                PsdCompression::Zip => predicted.extend_from_slice(row),
                PsdCompression::ZipPrediction => {
                    let start = predicted.len();
                    predicted.extend_from_slice(row);
                    predict(&mut predicted[start..], self.sample);
                }
                PsdCompression::Rle => {
                    let start = packed.len();
                    pack_bits(row, &mut packed);
                    let length = packed.len() - start;
                    if self.version == PsdVersion::Psb {
                        counts.extend_from_slice(&(length as u32).to_be_bytes());
                    } else {
                        let length = u16::try_from(length).map_err(|_| PsdError::Limit { what: "PackBits row bytes (use PSB)", requested: length as u64, limit: u64::from(u16::MAX) })?;
                        counts.extend_from_slice(&length.to_be_bytes());
                    }
                }
            }
            self.check(row.len())?;
        }
        if matches!(compression, PsdCompression::Zip | PsdCompression::ZipPrediction) {
            let (completed, total) = (self.completed, self.total);
            let keep_going = &mut *self.keep_going;
            packed = zlib(&predicted, &mut || keep_going(PsdProgress { completed: completed.min(total), total, done: false }))?;
        }
        Ok((counts, packed))
    }
}

/// 📏️ Bytes a channel of `rect` must hold.
fn expected(rect: PsdRect, sample: usize) -> usize {
    rect.width().saturating_mul(rect.height()).saturating_mul(sample)
}

fn plane_rect(layer: &PsdLayer, id: i16) -> Result<PsdRect, PsdError> {
    match id {
        -2 => layer.mask.as_ref().map(|mask| mask.rect),
        -3 => layer.mask.as_ref().and_then(PsdMask::real_rect),
        _ => Some(layer.rect),
    }
    .ok_or(PsdError::Malformed("a mask channel without a mask"))
}

fn empty_planes() -> impl Iterator<Item = PsdPlane> {
    (-1..3).map(|id| PsdPlane { id, data: Vec::new() })
}

struct Flat<'a> {
    layer: std::borrow::Cow<'a, PsdLayer>,
    section: Option<(u32, PsdBlend)>,
}

fn flatten<'a>(layers: &'a [PsdLayer], depth: usize, out: &mut Vec<Flat<'a>>) -> Result<(), PsdError> {
    for layer in layers {
        match &layer.group {
            Some(group) => {
                if depth >= 32 {
                    return Err(PsdError::Limit { what: "group depth", requested: depth as u64 + 1, limit: 32 });
                }
                let divider = PsdLayer { name: "</Layer group>".into(), planes: empty_planes().collect(), ..PsdLayer::default() };
                out.push(Flat { layer: std::borrow::Cow::Owned(divider), section: Some((3, PsdBlend::Normal)) });
                flatten(&group.children, depth + 1, out)?;
                let mut header = layer.clone();
                header.group = None;
                header.rect = PsdRect::default();
                header.planes.retain(|plane| plane.id < -1);
                header.planes.extend(empty_planes());
                header.blend = if layer.blend == PsdBlend::PassThrough { PsdBlend::Normal } else { layer.blend };
                out.push(Flat { layer: std::borrow::Cow::Owned(header), section: Some((if group.open { 1 } else { 2 }, layer.blend)) });
            }
            None => out.push(Flat { layer: std::borrow::Cow::Borrowed(layer), section: None }),
        }
    }
    Ok(())
}

fn layer_record(writer: &mut Writer<'_>, flat: &Flat<'_>, channels: &[(i16, usize)]) -> Result<Vec<usize>, PsdError> {
    let layer = flat.layer.as_ref();
    for value in [layer.rect.top, layer.rect.left, layer.rect.bottom, layer.rect.right] {
        writer.out.extend_from_slice(&value.to_be_bytes());
    }
    writer.u16(channels.len() as u16);
    let wide = writer.version == PsdVersion::Psb;
    let mut slots = Vec::new();
    for (id, _) in channels {
        writer.out.extend_from_slice(&id.to_be_bytes());
        slots.push(writer.out.len());
        writer.out.resize(writer.out.len() + if wide { 8 } else { 4 }, 0);
    }
    writer.out.extend_from_slice(b"8BIM");
    writer.out.extend_from_slice(&layer.blend.key());
    writer.out.extend_from_slice(&[layer.opacity, u8::from(layer.clipping), layer.flags, 0]);
    writer.sized(false, 2, |writer| {
        writer.sized(false, 1, |writer| {
            if let Some(mask) = &layer.mask {
                for value in [mask.rect.top, mask.rect.left, mask.rect.bottom, mask.rect.right] {
                    writer.out.extend_from_slice(&value.to_be_bytes());
                }
                writer.out.extend_from_slice(&[mask.default_color, mask.flags]);
                if mask.parameters.is_empty() {
                    writer.out.extend_from_slice(&[0, 0]);
                }
                writer.out.extend_from_slice(&mask.parameters);
            }
            Ok(())
        })?;
        writer.u32(layer.blending_ranges.len() as u32);
        writer.out.extend_from_slice(&layer.blending_ranges);
        let legacy: Vec<u8> = layer.name.chars().take(255).map(|character| if character.is_ascii() { character as u8 } else { b'?' }).collect();
        writer.out.push(legacy.len() as u8);
        writer.out.extend_from_slice(&legacy);
        writer.out.resize(writer.out.len() + (4 - (legacy.len() + 1) % 4) % 4, 0);
        let units: Vec<u16> = layer.name.encode_utf16().collect();
        let mut unicode = (units.len() as u32).to_be_bytes().to_vec();
        unicode.extend(units.iter().flat_map(|unit| unit.to_be_bytes()));
        unicode.resize(unicode.len().next_multiple_of(4), 0);
        writer.block(&PsdBlock::new(b"luni", unicode), 2)?;
        if let Some((kind, blend)) = flat.section {
            let mut data = kind.to_be_bytes().to_vec();
            if kind != 3 {
                data.extend_from_slice(b"8BIM");
                data.extend_from_slice(&blend.key());
            }
            writer.block(&PsdBlock::new(b"lsct", data), 2)?;
        }
        for block in layer.blocks.iter().filter(|block| !matches!(&block.key, b"luni" | b"lsct" | b"lsdk")) {
            writer.block(block, 2)?;
        }
        Ok(())
    })?;
    Ok(slots)
}

fn layer_info(writer: &mut Writer<'_>, flat: &[Flat<'_>], merged_alpha: bool, compression: PsdCompression) -> Result<(), PsdError> {
    let count = i16::try_from(flat.len()).map_err(|_| PsdError::Limit { what: "layers", requested: flat.len() as u64, limit: i16::MAX as u64 })?;
    writer.u16(if merged_alpha { -count } else { count } as u16);
    let mut slots = Vec::new();
    for entry in flat {
        let channels: Vec<(i16, usize)> = entry.layer.planes.iter().map(|plane| (plane.id, plane.data.len())).collect();
        slots.push(layer_record(writer, entry, &channels)?);
    }
    let wide = writer.version == PsdVersion::Psb;
    for (entry, slots) in flat.iter().zip(slots) {
        for (plane, slot) in entry.layer.planes.iter().zip(slots) {
            let rect = plane_rect(&entry.layer, plane.id)?;
            if plane.data.len() != expected(rect, writer.sample) {
                return Err(PsdError::Malformed("a channel whose length differs from its rectangle"));
            }
            let method = if plane.data.is_empty() { PsdCompression::Raw } else { compression };
            let (counts, data) = writer.channel(&plane.data, rect.width() * writer.sample, method)?;
            let start = writer.out.len();
            writer.u16(method.code());
            writer.out.extend_from_slice(&counts);
            writer.out.extend_from_slice(&data);
            writer.patch(slot, wide, writer.out.len() - start)?;
        }
    }
    Ok(())
}

/// 📤️ Writes `document` as PSD or PSB. Grayscale and RGB at 8 or 16 bit are writable.
pub fn encode_psd(document: &PsdDocument, options: PsdEncodeOptions, keep_going: &mut dyn FnMut(PsdProgress) -> bool) -> Result<Vec<u8>, PsdError> {
    let maximum = document.version.maximum_dimension();
    if document.width == 0 || document.height == 0 {
        return Err(PsdError::Malformed("the document size"));
    }
    if document.width > maximum || document.height > maximum {
        return Err(PsdError::Limit { what: "document side in pixels (use PSB)", requested: u64::from(document.width.max(document.height)), limit: u64::from(maximum) });
    }
    if document.depth != 8 && document.depth != 16 {
        return Err(PsdError::UnsupportedDepth(document.depth));
    }
    if !matches!(document.color_mode, PsdColorMode::Grayscale | PsdColorMode::Rgb) {
        return Err(PsdError::UnsupportedColorMode(document.color_mode.code()));
    }
    let sample = document.sample_bytes();
    let size = (document.width as usize).saturating_mul(document.height as usize).saturating_mul(sample);
    if !(document.color_mode.channels()..=56).contains(&document.composite.len()) || document.composite.iter().any(|plane| plane.len() != size) {
        return Err(PsdError::Malformed("the composite planes"));
    }
    let mut flat = Vec::new();
    flatten(&document.layers, 0, &mut flat)?;
    let total = flat.iter().flat_map(|entry| &entry.layer.planes).map(|plane| plane.data.len() as u64).sum::<u64>() + (size * document.composite.len()) as u64;
    let mut writer = Writer { out: Vec::new(), version: document.version, sample, completed: 0, total, keep_going };
    let wide = document.version == PsdVersion::Psb;
    writer.out.extend_from_slice(b"8BPS");
    writer.u16(if wide { 2 } else { 1 });
    writer.out.extend_from_slice(&[0; 6]);
    writer.u16(document.composite.len() as u16);
    writer.u32(document.height);
    writer.u32(document.width);
    writer.u16(document.depth);
    writer.u16(document.color_mode.code());
    writer.u32(0);
    writer.sized(false, 2, |writer| {
        for resource in &document.resources {
            writer.out.extend_from_slice(&resource.signature);
            writer.u16(resource.id);
            let name = &resource.name[..resource.name.len().min(255)];
            writer.out.push(name.len() as u8);
            writer.out.extend_from_slice(name);
            writer.out.resize(writer.out.len() + ((name.len() + 1) & 1), 0);
            writer.sized(false, 1, |writer| {
                writer.out.extend_from_slice(&resource.data);
                Ok(())
            })?;
            writer.out.resize(writer.out.len() + (resource.data.len() & 1), 0);
        }
        Ok(())
    })?;
    writer.sized(wide, 2, |writer| {
        let deep = document.depth == 16;
        writer.sized(wide, 4, |writer| if deep || flat.is_empty() { Ok(()) } else { layer_info(writer, &flat, document.merged_alpha, options.layers) })?;
        writer.u32(document.global_mask.len() as u32);
        writer.out.extend_from_slice(&document.global_mask);
        if deep && !flat.is_empty() {
            writer.out.extend_from_slice(b"8BIMLr16");
            writer.sized(wide, 4, |writer| layer_info(writer, &flat, document.merged_alpha, options.layers))?;
        }
        for block in document.blocks.iter().filter(|block| !(deep && matches!(&block.key, b"Lr16" | b"Layr"))) {
            writer.block(block, 4)?;
        }
        Ok(())
    })?;
    writer.u16(options.composite.code());
    let row_bytes = document.width as usize * sample;
    if matches!(options.composite, PsdCompression::Raw | PsdCompression::Rle) {
        let mut counts = Vec::new();
        let mut data = Vec::new();
        for plane in &document.composite {
            let (row_lengths, packed) = writer.channel(plane, row_bytes, options.composite)?;
            counts.extend(row_lengths);
            data.extend(packed);
        }
        writer.out.extend(counts);
        writer.out.extend(data);
    } else {
        let (_, data) = writer.channel(&document.composite.concat(), row_bytes, options.composite)?;
        writer.out.extend(data);
    }
    (writer.keep_going)(PsdProgress { completed: total, total, done: true });
    Ok(writer.out)
}
