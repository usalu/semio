//! 📤️ Writing. The caller's callback is asked after every row and while ZIP compresses, so a write can be cancelled.

use crate::compression::{pack_bits, predict, zlib};
use crate::decode::PSB_WIDE_KEYS;
use crate::*;

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

/// 🎛️ How channels and the composite are stored.
#[derive(Clone, Copy, Debug, Default)]
pub struct PsdEncodeOptions {
    pub layers: PsdCompression,
    pub composite: PsdCompression,
}

fn extent_limit() -> PsdError { PsdError::Limit { what: "section bytes (use PSB)", requested: u64::MAX, limit: u64::from(u32::MAX) } }

fn padded_length(length: usize, align: usize) -> Result<usize, PsdError> {
    length.checked_add((align - length % align) % align).ok_or_else(extent_limit)
}

fn block_framing(version: PsdVersion, key: &[u8; 4], bytes: usize, align: usize) -> Result<(bool, usize), PsdError> {
    let wide = version == PsdVersion::Psb && PSB_WIDE_KEYS.contains(&key);
    if !wide && bytes > u32::MAX as usize { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: bytes as u64, limit: u64::from(u32::MAX) }); }
    let header = if wide { 16_usize } else { 12_usize };
    Ok((wide, header.checked_add(padded_length(bytes, align)?).ok_or_else(extent_limit)?))
}

fn resource_framing(name_bytes: usize, data_bytes: usize) -> Result<usize, PsdError> {
    if data_bytes > u32::MAX as usize { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: data_bytes as u64, limit: u64::from(u32::MAX) }); }
    let name = padded_length(1 + name_bytes.min(255), 2)?;
    let data = padded_length(data_bytes, 2)?;
    let length = 10_usize.checked_add(name).and_then(|n| n.checked_add(data)).ok_or_else(extent_limit)?;
    if length > u32::MAX as usize { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: length as u64, limit: u64::from(u32::MAX) }); }
    Ok(length)
}

/// 📏️ The padded image-resources body and its four-byte length field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdResourcesExtent { pub body_bytes: u64, pub framed_bytes: u64 }

/// 📊️ Work and resources checked in one planning turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdResourcesExtentProgress { pub work: usize, pub checked_resources: usize, pub done: bool }

/// 🧮️ Allocation-free resource-section planning over the original resource slice.
pub struct PsdResourcesExtentPlan<'a> {
    resources: &'a [PsdResource],
    checked: usize,
    bytes: usize,
    extent: Option<PsdResourcesExtent>,
    fault: Option<PsdError>,
}

impl<'a> PsdResourcesExtentPlan<'a> {
    /// 🎟️ Starts from the ordered resources without reading their content.
    pub fn new(resources: &'a [PsdResource]) -> Self {
        Self { resources, checked: 0, bytes: 0, extent: if resources.is_empty() { Some(PsdResourcesExtent { body_bytes: 0, framed_bytes: 4 }) } else { None }, fault: None }
    }

    /// 🪜️ Checks at most `budget` resource records.
    pub fn advance(&mut self, budget: usize) -> Result<PsdResourcesExtentProgress, PsdError> {
        if let Some(error) = &self.fault { return Err(error.clone()); }
        let result = self.advance_inner(budget);
        if let Err(error) = &result { self.fault = Some(error.clone()); }
        result
    }

    fn advance_inner(&mut self, budget: usize) -> Result<PsdResourcesExtentProgress, PsdError> {
        let mut work = 0;
        while work < budget && self.checked < self.resources.len() {
            let resource = &self.resources[self.checked];
            let bytes = resource_framing(resource.name.len(), resource.data.len())?;
            self.bytes = self.bytes.checked_add(bytes).ok_or_else(extent_limit)?;
            if self.bytes > u32::MAX as usize { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: self.bytes as u64, limit: u64::from(u32::MAX) }); }
            self.checked += 1;
            work += 1;
        }
        if self.checked == self.resources.len() && self.extent.is_none() {
            let body = padded_length(self.bytes, 2)?;
            if body > u32::MAX as usize { return Err(extent_limit()); }
            self.extent = Some(PsdResourcesExtent { body_bytes: body as u64, framed_bytes: body as u64 + 4 });
        }
        Ok(PsdResourcesExtentProgress { work, checked_resources: self.checked, done: self.extent.is_some() })
    }

    /// 🛑️ Cancels a pending plan.
    pub fn cancel(&mut self) { if self.extent.is_none() && self.fault.is_none() { self.fault = Some(PsdError::Cancelled); } }

    /// 📦️ Returns the exact result after all records have been checked.
    pub fn extent(&self) -> Option<PsdResourcesExtent> { if self.fault.is_none() { self.extent } else { None } }

    /// 📤️ Transfers a completed plan into an emitter borrowing the same resources.
    pub fn into_emitter(self) -> Result<PsdResourcesEmitCursor<'a>, PsdError> {
        if let Some(error) = self.fault { return Err(error); }
        let extent = self.extent.ok_or(PsdError::Malformed("an incomplete image resource extent"))?;
        Ok(PsdResourcesEmitCursor { resources: self.resources, extent, resource: 0, offset: 0, emitted: 0, cancelled: false })
    }
}

/// 📊️ Bytes emitted and work spent by one resource-output turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdResourcesEmitProgress { pub written_bytes: usize, pub work: usize, pub total_written: u64, pub total_bytes: u64, pub done: bool }

/// 🧵️ Append-only resource output borrowing the exact successfully planned slice.
pub struct PsdResourcesEmitCursor<'a> {
    resources: &'a [PsdResource],
    extent: PsdResourcesExtent,
    resource: usize,
    offset: usize,
    emitted: u64,
    cancelled: bool,
}

impl PsdResourcesEmitCursor<'_> {
    /// 🪜️ Writes at most the output capacity and `budget` bytes without allocating.
    pub fn advance(&mut self, output: &mut [u8], budget: usize) -> Result<PsdResourcesEmitProgress, PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled); }
        let mut written = 0;
        let maximum = output.len().min(budget);
        while written < maximum && self.emitted < self.extent.framed_bytes {
            let byte = if self.emitted < 4 {
                (self.extent.body_bytes as u32).to_be_bytes()[self.emitted as usize]
            } else {
                let resource = self.resources.get(self.resource).ok_or(PsdError::Malformed("an image resource extent"))?;
                let length = resource_framing(resource.name.len(), resource.data.len())?;
                let name = resource.name.len().min(255);
                let data_length = 6 + padded_length(name + 1, 2)?;
                let data_start = data_length + 4;
                let at = self.offset;
                let byte = if at < 4 { resource.signature[at] }
                    else if at < 6 { resource.id.to_be_bytes()[at - 4] }
                    else if at == 6 { name as u8 }
                    else if at < 7 + name { resource.name[at - 7] }
                    else if at < data_length { 0 }
                    else if at < data_start { (resource.data.len() as u32).to_be_bytes()[at - data_length] }
                    else if at < data_start + resource.data.len() { resource.data[at - data_start] }
                    else { 0 };
                self.offset += 1;
                if self.offset == length { self.resource += 1; self.offset = 0; }
                byte
            };
            output[written] = byte;
            written += 1;
            self.emitted += 1;
        }
        let done = self.emitted == self.extent.framed_bytes;
        if done && (self.resource != self.resources.len() || self.offset != 0) { return Err(PsdError::Malformed("an image resource extent")); }
        Ok(PsdResourcesEmitProgress { written_bytes: written, work: written, total_written: self.emitted, total_bytes: self.extent.framed_bytes, done })
    }

    /// 🛑️ Cancels subsequent output without taking ownership of the source.
    pub fn cancel(&mut self) { self.cancelled = true; }
}

/// 📏️ The padded layer extra body and its four-byte record field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdLayerExtraExtent { pub body_bytes: u64, pub framed_bytes: u64 }

/// 📊️ Work consumed by one layer extra-data planning turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdLayerExtraExtentProgress { pub work: usize, pub done: bool }

/// 🧮️ Allocation-free, bounded traversal of one borrowed layer's extra-data metadata.
pub struct PsdLayerExtraExtentPlan<'a> {
    layer: &'a PsdLayer,
    version: PsdVersion,
    section: Option<u32>,
    chars: std::str::Chars<'a>,
    name_done: bool,
    name_chars: usize,
    utf16_units: usize,
    block: usize,
    block_bytes: usize,
    extent: Option<PsdLayerExtraExtent>,
    fault: Option<PsdError>,
}

impl<'a> PsdLayerExtraExtentPlan<'a> {
    /// 🎟️ Starts from the exact layer; `section` is the synthetic divider kind when one is emitted.
    pub fn new(layer: &'a PsdLayer, version: PsdVersion, section: Option<u32>) -> Result<Self, PsdError> {
        Ok(Self::named(layer, &layer.name, version, section))
    }

    fn named(layer: &'a PsdLayer, name: &'a str, version: PsdVersion, section: Option<u32>) -> Self {
        Self { layer, version, section, chars: name.chars(), name_done: false, name_chars: 0, utf16_units: 0, block: 0, block_bytes: 0, extent: None, fault: None }
    }

    /// 🪜️ Examines at most `budget` name scalars, block headers or terminal steps.
    pub fn advance(&mut self, budget: usize) -> Result<PsdLayerExtraExtentProgress, PsdError> {
        if let Some(error) = &self.fault { return Err(error.clone()); }
        let result = self.advance_inner(budget);
        if let Err(error) = &result { self.fault = Some(error.clone()); }
        result
    }

    fn advance_inner(&mut self, budget: usize) -> Result<PsdLayerExtraExtentProgress, PsdError> {
        let mut work = 0;
        while work < budget && self.extent.is_none() {
            work += 1;
            if !self.name_done {
                if let Some(character) = self.chars.next() {
                    self.name_chars = self.name_chars.checked_add(1).ok_or_else(extent_limit)?;
                    self.utf16_units = self.utf16_units.checked_add(character.len_utf16()).ok_or_else(extent_limit)?;
                } else { self.name_done = true; }
                continue;
            }
            if let Some(block) = self.layer.blocks.get(self.block) {
                self.block += 1;
                if !matches!(&block.key, b"luni" | b"lsct" | b"lsdk") {
                    let (_, length) = block_framing(self.version, &block.key, block.data.len(), 2)?;
                    self.block_bytes = self.block_bytes.checked_add(length).ok_or_else(extent_limit)?;
                }
                continue;
            }
            let mask = match &self.layer.mask {
                Some(mask) => 18_usize.checked_add(if mask.parameters.is_empty() { 2 } else { mask.parameters.len() }).ok_or_else(extent_limit)?,
                None => 0,
            };
            if mask > u32::MAX as usize || self.layer.blending_ranges.len() > u32::MAX as usize { return Err(extent_limit()); }
            let legacy = padded_length(1 + self.name_chars.min(255), 4)?;
            let unicode = padded_length(self.utf16_units.checked_mul(2).and_then(|n| n.checked_add(4)).ok_or_else(extent_limit)?, 4)?;
            let (_, unicode_block) = block_framing(self.version, b"luni", unicode, 2)?;
            let section = if let Some(kind) = self.section { block_framing(self.version, b"lsct", if kind == 3 { 4 } else { 12 }, 2)?.1 } else { 0 };
            let body = [4, mask, 4, self.layer.blending_ranges.len(), legacy, unicode_block, section, self.block_bytes].into_iter().try_fold(0_usize, |sum, n| sum.checked_add(n).ok_or_else(extent_limit))?;
            let body = padded_length(body, 2)?;
            if body > u32::MAX as usize { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: body as u64, limit: u64::from(u32::MAX) }); }
            self.extent = Some(PsdLayerExtraExtent { body_bytes: body as u64, framed_bytes: body as u64 + 4 });
        }
        Ok(PsdLayerExtraExtentProgress { work, done: self.extent.is_some() })
    }

    /// 🛑️ Cancels a pending plan.
    pub fn cancel(&mut self) { if self.extent.is_none() && self.fault.is_none() { self.fault = Some(PsdError::Cancelled); } }

    /// 📦️ Returns the exact result only after the entire metadata has been checked.
    pub fn extent(&self) -> Option<PsdLayerExtraExtent> { if self.fault.is_none() { self.extent } else { None } }
}

/// 📏️ Bounds for the merged image data section, including its compression code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdCompositeExtent {
    pub exact_bytes: Option<u64>,
    pub maximum_bytes: Option<u64>,
    pub rle_row_may_exceed_format_limit: bool,
}

/// 📊️ The number of composite planes checked by an extent planning turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdCompositeExtentProgress {
    pub checked_planes: usize,
    pub total_planes: usize,
    pub done: bool,
}

/// 📐️ A merged-image layout before its planes have been materialized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdCompositeShape {
    pub version: PsdVersion,
    pub width: u32,
    pub height: u32,
    pub depth: u16,
    pub color_mode: PsdColorMode,
    pub planes: usize,
}

/// 🧮️ Quotes only the section implied by a shape; plane contents still require validation.
pub fn psd_composite_shape_extent(shape: PsdCompositeShape, compression: PsdCompression) -> Result<PsdCompositeExtent, PsdError> {
    let maximum = shape.version.maximum_dimension();
    if shape.width == 0 || shape.height == 0 { return Err(PsdError::Malformed("the document size")); }
    if shape.width > maximum || shape.height > maximum { return Err(PsdError::Limit { what: "document side in pixels (use PSB)", requested: u64::from(shape.width.max(shape.height)), limit: u64::from(maximum) }); }
    if shape.depth != 8 && shape.depth != 16 { return Err(PsdError::UnsupportedDepth(shape.depth)); }
    if !matches!(shape.color_mode, PsdColorMode::Grayscale | PsdColorMode::Rgb) { return Err(PsdError::UnsupportedColorMode(shape.color_mode.code())); }
    if !(shape.color_mode.channels()..=56).contains(&shape.planes) { return Err(PsdError::Malformed("the composite planes")); }
    let sample = u64::from(shape.depth / 8);
    let plane_bytes = u64::from(shape.width) * u64::from(shape.height) * sample;
    let total = plane_bytes.checked_mul(shape.planes as u64);
    let row = u64::from(shape.width) * sample;
    let maximum_bytes = match compression {
        PsdCompression::Raw => total.and_then(|n| n.checked_add(2)),
        PsdCompression::Rle => {
            let count_bytes = if shape.version == PsdVersion::Psb { 4_u64 } else { 2_u64 };
            u64::from(shape.height).checked_mul(shape.planes as u64).and_then(|n| n.checked_mul(count_bytes)).and_then(|n| total.and_then(|bytes| bytes.checked_mul(2)).and_then(|bytes| n.checked_add(bytes))).and_then(|n| n.checked_add(2))
        }
        PsdCompression::Zip | PsdCompression::ZipPrediction => total.filter(|n| *n <= u64::from(u32::MAX)).and_then(|n| n.checked_mul(9)).and_then(|n| n.checked_add(17)).map(|n| n / 8).and_then(|n| n.checked_add(8)),
    };
    Ok(PsdCompositeExtent { exact_bytes: if compression == PsdCompression::Raw { maximum_bytes } else { None }, maximum_bytes, rle_row_may_exceed_format_limit: compression == PsdCompression::Rle && shape.version == PsdVersion::Psd && row.saturating_mul(2) > u64::from(u16::MAX) })
}

/// 🧮️ Allocation-free validation and extent planning over one borrowed document.
pub struct PsdCompositeExtentPlan<'a> {
    document: &'a PsdDocument,
    plane_bytes: usize,
    checked: usize,
    extent: PsdCompositeExtent,
    fault: Option<PsdError>,
}

impl<'a> PsdCompositeExtentPlan<'a> {
    /// 🎟️ Starts planning; no plane bytes are read or allocated.
    pub fn new(document: &'a PsdDocument, compression: PsdCompression) -> Result<Self, PsdError> {
        let shape = PsdCompositeShape { version: document.version, width: document.width, height: document.height, depth: document.depth, color_mode: document.color_mode, planes: document.composite.len() };
        let extent = psd_composite_shape_extent(shape, compression)?;
        let sample = document.sample_bytes();
        let plane_bytes = (document.width as usize).saturating_mul(document.height as usize).saturating_mul(sample);
        Ok(Self { document, plane_bytes, checked: 0, extent, fault: None })
    }

    /// 🪜️ Checks at most `budget` plane lengths and reports the current frontier.
    pub fn advance(&mut self, budget: usize) -> Result<PsdCompositeExtentProgress, PsdError> {
        if let Some(error) = &self.fault { return Err(error.clone()); }
        let total = self.document.composite.len();
        for plane in &self.document.composite[self.checked..self.checked.saturating_add(budget).min(total)] {
            if plane.len() != self.plane_bytes {
                self.fault = Some(PsdError::Malformed("the composite planes"));
                return Err(self.fault.clone().unwrap());
            }
            self.checked += 1;
        }
        Ok(PsdCompositeExtentProgress { checked_planes: self.checked, total_planes: total, done: self.checked == total })
    }

    /// 🛑️ Cancels a pending plan without retaining any output allocation.
    pub fn cancel(&mut self) { if self.checked != self.document.composite.len() { self.fault = Some(PsdError::Cancelled); } }

    /// 📦️ Returns the bounds only after every plane has been checked.
    pub fn extent(&self) -> Option<PsdCompositeExtent> { if self.fault.is_none() && self.checked == self.document.composite.len() { Some(self.extent) } else { None } }

    /// 📤️ Transfers a complete Raw plan into a cursor over its original planes.
    pub fn into_raw_emitter(self) -> Result<PsdRawCompositeEmitCursor<'a>, PsdError> {
        let total = self.extent().and_then(|extent| extent.exact_bytes).ok_or(PsdError::Malformed("an incomplete raw composite plan"))?;
        let row_bytes = (self.document.width as usize).checked_mul(self.document.sample_bytes()).ok_or_else(extent_limit)?;
        Ok(PsdRawCompositeEmitCursor { planes: &self.document.composite, row_bytes, plane: 0, offset: 0, emitted: 0, total, cancelled: false })
    }
}

/// 📊️ Bytes emitted and the completed row, if any, in one composite turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawCompositeEmitProgress { pub written_bytes: usize, pub work: usize, pub total_written: u64, pub total_bytes: u64, pub completed_row_bytes: usize, pub done: bool }

/// 🧵️ Bounded Raw output borrowing the exact validated composite planes.
pub struct PsdRawCompositeEmitCursor<'a> {
    planes: &'a [Vec<u8>], row_bytes: usize, plane: usize, offset: usize,
    emitted: u64, total: u64, cancelled: bool,
}

impl PsdRawCompositeEmitCursor<'_> {
    /// 🪜️ Writes at most the budget and stops at the next complete row.
    pub fn advance(&mut self, output: &mut [u8], budget: usize) -> Result<PsdRawCompositeEmitProgress, PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled); }
        let limit = output.len().min(budget);
        let mut written = 0;
        let mut completed_row_bytes = 0;
        if self.emitted < 2 {
            let count = limit.min((2 - self.emitted) as usize);
            output[..count].fill(0);
            written += count;
            self.emitted += count as u64;
        }
        if written < limit && self.plane < self.planes.len() && self.emitted >= 2 {
            let data = &self.planes[self.plane];
            let row_left = self.row_bytes - self.offset % self.row_bytes;
            let count = (limit - written).min(row_left).min(data.len() - self.offset);
            output[written..written + count].copy_from_slice(&data[self.offset..self.offset + count]);
            written += count;
            self.offset += count;
            self.emitted += count as u64;
            if count == row_left { completed_row_bytes = self.row_bytes; }
            if self.offset == data.len() { self.plane += 1; self.offset = 0; }
        }
        Ok(PsdRawCompositeEmitProgress { written_bytes: written, work: written, total_written: self.emitted, total_bytes: self.total, completed_row_bytes, done: self.emitted == self.total })
    }

    /// 🛑️ Cancels subsequent output without taking ownership of the source.
    pub fn cancel(&mut self) { self.cancelled = true; }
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

    #[cfg(test)]
    fn raw_rows(&mut self, data: &[u8], row_bytes: usize) -> Result<(), PsdError> {
        if data.is_empty() { return Ok(()); }
        for row in data.chunks(row_bytes) {
            self.out.extend_from_slice(row);
            self.check(row.len())?;
        }
        Ok(())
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

    fn block_prefix(&mut self, signature: &[u8; 4], key: &[u8; 4], length: usize, align: usize) -> Result<usize, PsdError> {
        let (wide, framed) = block_framing(self.version, key, length, align)?;
        let end = self.out.len().checked_add(framed).ok_or_else(extent_limit)?;
        self.out.extend_from_slice(signature);
        self.out.extend_from_slice(key);
        let at = self.out.len();
        self.out.resize(at + if wide { 8 } else { 4 }, 0);
        self.patch(at, wide, length)?;
        Ok(end)
    }

    fn block(&mut self, block: &PsdBlock, align: usize) -> Result<(), PsdError> {
        let end = self.block_prefix(&block.signature, &block.key, block.data.len(), align)?;
        self.out.extend_from_slice(&block.data);
        self.out.resize(end, 0);
        Ok(())
    }

    /// 🗜️ Row lengths (empty unless PackBits) and data of `rows` rows of `row_bytes`.
    fn channel(&mut self, data: &[u8], row_bytes: usize, compression: PsdCompression) -> Result<(Vec<u8>, Vec<u8>), PsdError> {
        self.channel_planes(std::iter::once(data), row_bytes, compression)
    }

    fn channel_planes<'a>(&mut self, planes: impl IntoIterator<Item = &'a [u8]>, row_bytes: usize, compression: PsdCompression) -> Result<(Vec<u8>, Vec<u8>), PsdError> {
        let mut counts = Vec::new();
        let mut packed = Vec::new();
        let mut predicted = Vec::new();
        let mut has_data = false;
        for row in planes.into_iter().filter(|data| !data.is_empty()).flat_map(|data| data.chunks(row_bytes)) {
            has_data = true;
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
        if has_data && matches!(compression, PsdCompression::Zip | PsdCompression::ZipPrediction) {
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

/// 📏️ The record entry and uncompressed channel bytes for one layer plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerChannelExtent {
    pub channel_id: i16,
    pub record_entry_bytes: u8,
    pub channel_bytes: u64,
}

/// 🧮️ Quotes one Raw channel from its declared layer metadata without allocating its samples.
pub fn psd_raw_layer_channel_extent(layer: &PsdLayer, channel_id: i16, data_bytes: usize, depth: u16, version: PsdVersion) -> Result<PsdRawLayerChannelExtent, PsdError> {
    if depth != 8 && depth != 16 { return Err(PsdError::UnsupportedDepth(depth)); }
    let rect = plane_rect(layer, channel_id)?;
    if data_bytes != expected(rect, usize::from(depth / 8)) { return Err(PsdError::Malformed("a channel whose length differs from its rectangle")); }
    let length = data_bytes.checked_add(2).ok_or(PsdError::Limit { what: "section bytes (use PSB)", requested: u64::MAX, limit: u64::from(u32::MAX) })?;
    if version == PsdVersion::Psd && length > u32::MAX as usize { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: length as u64, limit: u64::from(u32::MAX) }); }
    Ok(PsdRawLayerChannelExtent { channel_id, record_entry_bytes: if version == PsdVersion::Psb { 10 } else { 6 }, channel_bytes: length as u64 })
}

/// 📊️ Bytes emitted and the completed row, if any, in one channel turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerChannelEmitProgress {
    pub written_bytes: usize,
    pub work: usize,
    pub total_written: u64,
    pub total_bytes: u64,
    pub completed_row_bytes: usize,
    pub done: bool,
}

/// 🧵️ Bounded Raw output borrowing one validated plane from its layer.
pub struct PsdRawLayerChannelEmitCursor<'a> {
    data: &'a [u8],
    row_bytes: usize,
    extent: PsdRawLayerChannelExtent,
    emitted: u64,
    cancelled: bool,
}

impl<'a> PsdRawLayerChannelEmitCursor<'a> {
    /// 🎟️ Validates the exact plane, its selected rectangle and its record framing.
    pub fn new(layer: &'a PsdLayer, plane_index: usize, depth: u16, version: PsdVersion) -> Result<Self, PsdError> {
        let plane = layer.planes.get(plane_index).ok_or(PsdError::Malformed("a layer channel index"))?;
        let extent = psd_raw_layer_channel_extent(layer, plane.id, plane.data.len(), depth, version)?;
        let rect = plane_rect(layer, plane.id)?;
        let row_bytes = if plane.data.is_empty() { 0 } else { rect.width().checked_mul(usize::from(depth / 8)).ok_or_else(extent_limit)? };
        Ok(Self { data: &plane.data, row_bytes, extent, emitted: 0, cancelled: false })
    }

    /// 📏️ The checked record entry and framed channel length.
    pub fn extent(&self) -> PsdRawLayerChannelExtent { self.extent }

    /// 🪜️ Writes at most the budget and stops at the next complete row.
    pub fn advance(&mut self, output: &mut [u8], budget: usize) -> Result<PsdRawLayerChannelEmitProgress, PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled); }
        let limit = output.len().min(budget);
        let mut written = 0;
        let mut completed_row_bytes = 0;
        if self.emitted < 2 {
            let count = limit.min((2 - self.emitted) as usize);
            output[..count].fill(0);
            written += count;
            self.emitted += count as u64;
        }
        if written < limit && self.emitted >= 2 && self.emitted < self.extent.channel_bytes {
            let start = (self.emitted - 2) as usize;
            let row_left = self.row_bytes - start % self.row_bytes;
            let count = (limit - written).min(row_left).min(self.data.len() - start);
            output[written..written + count].copy_from_slice(&self.data[start..start + count]);
            written += count;
            self.emitted += count as u64;
            if count == row_left { completed_row_bytes = self.row_bytes; }
        }
        Ok(PsdRawLayerChannelEmitProgress { written_bytes: written, work: written, total_written: self.emitted, total_bytes: self.extent.channel_bytes, completed_row_bytes, done: self.emitted == self.extent.channel_bytes })
    }

    /// 🛑️ Cancels subsequent output without taking ownership of the source.
    pub fn cancel(&mut self) { self.cancelled = true; }
}

fn layer_record_extent(channels: usize, version: PsdVersion, extra_framed: u64) -> Result<u64, PsdError> {
    let entry = if version == PsdVersion::Psb { 10_u64 } else { 6_u64 };
    u64::try_from(channels).ok().and_then(|n| n.checked_mul(entry)).and_then(|n| n.checked_add(30)).and_then(|n| n.checked_add(extra_framed)).ok_or_else(extent_limit)
}

/// 📏️ One physical layer record and its Raw channel payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerExtent { pub record_bytes: u64, pub channel_bytes: u64, pub total_bytes: u64 }

/// 📊️ Work consumed while planning one Raw layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerExtentProgress { pub work: usize, pub done: bool }

/// 🧮️ Allocation-free, bounded planning for one concrete Raw layer record.
pub struct PsdRawLayerExtentPlan<'a> {
    layer: &'a PsdLayer,
    depth: u16,
    version: PsdVersion,
    extra: PsdLayerExtraExtentPlan<'a>,
    record: Option<u64>,
    plane: usize,
    channel_bytes: u64,
    extent: Option<PsdRawLayerExtent>,
    fault: Option<PsdError>,
}

impl<'a> PsdRawLayerExtentPlan<'a> {
    /// 🎟️ Starts from the concrete layer and the section kind that will be written.
    pub fn new(layer: &'a PsdLayer, depth: u16, version: PsdVersion, section: Option<u32>) -> Result<Self, PsdError> {
        if depth != 8 && depth != 16 { return Err(PsdError::UnsupportedDepth(depth)); }
        if layer.planes.len() > u16::MAX as usize { return Err(PsdError::Limit { what: "layer channels", requested: layer.planes.len() as u64, limit: u64::from(u16::MAX) }); }
        Ok(Self { layer, depth, version, extra: PsdLayerExtraExtentPlan::new(layer, version, section)?, record: None, plane: 0, channel_bytes: 0, extent: None, fault: None })
    }

    /// 🪜️ Advances by at most `budget` metadata or channel steps.
    pub fn advance(&mut self, budget: usize) -> Result<PsdRawLayerExtentProgress, PsdError> {
        if let Some(error) = &self.fault { return Err(error.clone()); }
        let result = self.advance_inner(budget);
        if let Err(error) = &result { self.fault = Some(error.clone()); }
        result
    }

    fn advance_inner(&mut self, budget: usize) -> Result<PsdRawLayerExtentProgress, PsdError> {
        let mut work = 0;
        if self.extra.extent().is_none() {
            let progress = self.extra.advance(budget)?;
            work = progress.work;
            if !progress.done { return Ok(PsdRawLayerExtentProgress { work, done: false }); }
        }
        while work < budget && self.extent.is_none() {
            work += 1;
            if self.record.is_none() {
                self.record = Some(layer_record_extent(self.layer.planes.len(), self.version, self.extra.extent().unwrap().framed_bytes)?);
            } else if let Some(plane) = self.layer.planes.get(self.plane) {
                let channel = psd_raw_layer_channel_extent(self.layer, plane.id, plane.data.len(), self.depth, self.version)?;
                self.channel_bytes = self.channel_bytes.checked_add(channel.channel_bytes).ok_or_else(extent_limit)?;
                self.plane += 1;
            }
            if let Some(record_bytes) = self.record.filter(|_| self.plane == self.layer.planes.len()) {
                self.extent = Some(PsdRawLayerExtent { record_bytes, channel_bytes: self.channel_bytes, total_bytes: record_bytes.checked_add(self.channel_bytes).ok_or_else(extent_limit)? });
            }
        }
        Ok(PsdRawLayerExtentProgress { work, done: self.extent.is_some() })
    }

    /// 🛑️ Cancels a pending plan.
    pub fn cancel(&mut self) { if self.extent.is_none() && self.fault.is_none() { self.extra.cancel(); self.fault = Some(PsdError::Cancelled); } }

    /// 📦️ Returns the result only after all metadata and channels have been checked.
    pub fn extent(&self) -> Option<PsdRawLayerExtent> { if self.fault.is_none() { self.extent } else { None } }
}

/// 📏️ A Raw layer-info body, its padding and its PSD/PSB length field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerInfoExtent {
    pub signed_layer_count: Option<i16>,
    pub body_bytes: u64,
    pub padded_body_bytes: u64,
    pub framed_bytes: u64,
}

fn raw_layer_info_framing(count: usize, merged_alpha: bool, version: PsdVersion, records: u64, channels: u64) -> Result<PsdRawLayerInfoExtent, PsdError> {
    let count = i16::try_from(count).map_err(|_| PsdError::Limit { what: "layers", requested: count as u64, limit: i16::MAX as u64 })?;
    let signed_layer_count = if count == 0 { None } else { Some(if merged_alpha { -count } else { count }) };
    let body_bytes = if count == 0 { 0 } else { records.checked_add(channels).and_then(|n| n.checked_add(2)).ok_or_else(extent_limit)? };
    let padded_body_bytes = body_bytes.checked_add((4 - body_bytes % 4) % 4).ok_or_else(extent_limit)?;
    if version == PsdVersion::Psd && padded_body_bytes > u64::from(u32::MAX) { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: padded_body_bytes, limit: u64::from(u32::MAX) }); }
    let framed_bytes = padded_body_bytes.checked_add(if version == PsdVersion::Psb { 8 } else { 4 }).ok_or_else(extent_limit)?;
    Ok(PsdRawLayerInfoExtent { signed_layer_count, body_bytes, padded_body_bytes, framed_bytes })
}

/// 📊️ Work and ordered physical layers accepted by one planning turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerInfoExtentProgress { pub work: usize, pub accepted_layers: usize, pub done: bool }

/// 🧮️ Accumulates already-validated Raw physical layers in their writer order.
pub struct PsdRawLayerInfoExtentPlan {
    count: usize,
    merged_alpha: bool,
    version: PsdVersion,
    accepted: usize,
    records: u64,
    channels: u64,
    extent: Option<PsdRawLayerInfoExtent>,
    fault: Option<PsdError>,
}

impl PsdRawLayerInfoExtentPlan {
    /// 🎟️ Starts from the concrete physical layer count after group flattening.
    pub fn new(count: usize, merged_alpha: bool, version: PsdVersion) -> Result<Self, PsdError> {
        let empty = raw_layer_info_framing(count, merged_alpha, version, 0, 0)?;
        Ok(Self { count, merged_alpha, version, accepted: 0, records: 0, channels: 0, extent: if count == 0 { Some(empty) } else { None }, fault: None })
    }

    /// 🪜️ Accepts at most one exact layer extent when the caller provides work budget.
    pub fn advance(&mut self, ordinal: usize, layer: PsdRawLayerExtent, budget: usize) -> Result<PsdRawLayerInfoExtentProgress, PsdError> {
        if let Some(error) = &self.fault { return Err(error.clone()); }
        if budget == 0 { return Ok(PsdRawLayerInfoExtentProgress { work: 0, accepted_layers: self.accepted, done: self.extent.is_some() }); }
        let result = self.advance_one(ordinal, layer);
        if let Err(error) = &result { self.fault = Some(error.clone()); }
        result
    }

    fn advance_one(&mut self, ordinal: usize, layer: PsdRawLayerExtent) -> Result<PsdRawLayerInfoExtentProgress, PsdError> {
        if self.extent.is_some() || ordinal != self.accepted || layer.record_bytes.checked_add(layer.channel_bytes) != Some(layer.total_bytes) { return Err(PsdError::Malformed("the ordered raw layer extents")); }
        self.records = self.records.checked_add(layer.record_bytes).ok_or_else(extent_limit)?;
        self.channels = self.channels.checked_add(layer.channel_bytes).ok_or_else(extent_limit)?;
        self.accepted += 1;
        if self.accepted == self.count { self.extent = Some(raw_layer_info_framing(self.count, self.merged_alpha, self.version, self.records, self.channels)?); }
        Ok(PsdRawLayerInfoExtentProgress { work: 1, accepted_layers: self.accepted, done: self.extent.is_some() })
    }

    /// 🛑️ Cancels a pending plan.
    pub fn cancel(&mut self) { if self.extent.is_none() && self.fault.is_none() { self.fault = Some(PsdError::Cancelled); } }

    /// 📦️ Returns the result only when every ordered layer was accepted.
    pub fn extent(&self) -> Option<PsdRawLayerInfoExtent> { if self.fault.is_none() { self.extent } else { None } }
}

fn global_mask_length(length: usize) -> Result<u32, PsdError> {
    u32::try_from(length).map_err(|_| PsdError::Limit { what: "global mask bytes", requested: length as u64, limit: u64::from(u32::MAX) })
}

fn include_global_block(depth: u16, key: &[u8; 4]) -> bool { !(depth == 16 && matches!(key, b"Lr16" | b"Layr")) }

/// 📏️ The outer layer-and-mask body, padding and PSD/PSB length field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerMaskExtent { pub body_bytes: u64, pub padded_body_bytes: u64, pub framed_bytes: u64 }

fn layer_mask_framing(version: PsdVersion, primary: u64, mask: u32, synthetic: u64, blocks: u64) -> Result<PsdRawLayerMaskExtent, PsdError> {
    let body_bytes = primary.checked_add(4).and_then(|n| n.checked_add(u64::from(mask))).and_then(|n| n.checked_add(synthetic)).and_then(|n| n.checked_add(blocks)).ok_or_else(extent_limit)?;
    let padded_body_bytes = body_bytes.checked_add(body_bytes % 2).ok_or_else(extent_limit)?;
    if version == PsdVersion::Psd && padded_body_bytes > u64::from(u32::MAX) { return Err(PsdError::Limit { what: "section bytes (use PSB)", requested: padded_body_bytes, limit: u64::from(u32::MAX) }); }
    let framed_bytes = padded_body_bytes.checked_add(if version == PsdVersion::Psb { 8 } else { 4 }).ok_or_else(extent_limit)?;
    Ok(PsdRawLayerMaskExtent { body_bytes, padded_body_bytes, framed_bytes })
}

/// 📊️ Work and global blocks checked in one planning turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerMaskExtentProgress { pub work: usize, pub checked_blocks: usize, pub done: bool }

/// 🧮️ Allocation-free outer section planning over the same borrowed document.
pub struct PsdRawLayerMaskExtentPlan<'a> {
    document: &'a PsdDocument,
    primary: u64,
    mask: u32,
    synthetic: u64,
    block: usize,
    blocks: u64,
    extent: Option<PsdRawLayerMaskExtent>,
    fault: Option<PsdError>,
}

impl<'a> PsdRawLayerMaskExtentPlan<'a> {
    /// 🎟️ Starts from the exact physical layer-info quote for this document.
    pub fn new(document: &'a PsdDocument, physical_layers: usize, info: PsdRawLayerInfoExtent) -> Result<Self, PsdError> {
        if document.depth != 8 && document.depth != 16 { return Err(PsdError::UnsupportedDepth(document.depth)); }
        let body = if physical_layers == 0 { 0 } else { info.body_bytes.checked_sub(2).ok_or(PsdError::Malformed("the raw layer-info extent"))? };
        if raw_layer_info_framing(physical_layers, document.merged_alpha, document.version, body, 0)? != info { return Err(PsdError::Malformed("the raw layer-info extent")); }
        let field = if document.version == PsdVersion::Psb { 8 } else { 4 };
        let deep = document.depth == 16;
        let primary = if deep || physical_layers == 0 { field } else { info.framed_bytes };
        let synthetic = if deep && physical_layers != 0 { info.framed_bytes.checked_add(8).ok_or_else(extent_limit)? } else { 0 };
        Ok(Self { document, primary, mask: global_mask_length(document.global_mask.len())?, synthetic, block: 0, blocks: 0, extent: None, fault: None })
    }

    /// 🪜️ Examines at most `budget` block headers or terminal steps.
    pub fn advance(&mut self, budget: usize) -> Result<PsdRawLayerMaskExtentProgress, PsdError> {
        if let Some(error) = &self.fault { return Err(error.clone()); }
        let result = self.advance_inner(budget);
        if let Err(error) = &result { self.fault = Some(error.clone()); }
        result
    }

    fn advance_inner(&mut self, budget: usize) -> Result<PsdRawLayerMaskExtentProgress, PsdError> {
        let mut work = 0;
        while work < budget && self.extent.is_none() {
            work += 1;
            if let Some(block) = self.document.blocks.get(self.block) {
                self.block += 1;
                if include_global_block(self.document.depth, &block.key) {
                    let (_, bytes) = block_framing(self.document.version, &block.key, block.data.len(), 4)?;
                    self.blocks = self.blocks.checked_add(bytes as u64).ok_or_else(extent_limit)?;
                }
            } else {
                self.extent = Some(layer_mask_framing(self.document.version, self.primary, self.mask, self.synthetic, self.blocks)?);
            }
        }
        Ok(PsdRawLayerMaskExtentProgress { work, checked_blocks: self.block, done: self.extent.is_some() })
    }

    /// 🛑️ Cancels a pending plan.
    pub fn cancel(&mut self) { if self.extent.is_none() && self.fault.is_none() { self.fault = Some(PsdError::Cancelled); } }

    /// 📦️ Returns the result only after every global block was checked.
    pub fn extent(&self) -> Option<PsdRawLayerMaskExtent> { if self.fault.is_none() { self.extent } else { None } }
}

/// 📍️ Byte offsets in one Raw PSD/PSB file produced by this encoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawDocumentLayout {
    pub resources_offset: u64,
    pub layer_mask_offset: u64,
    pub composite_offset: u64,
    pub total_bytes: u64,
}

fn raw_document_framing(resources: u64, layer_mask: u64, composite: u64) -> Result<PsdRawDocumentLayout, PsdError> {
    let resources_offset = 30_u64;
    let layer_mask_offset = resources_offset.checked_add(resources).ok_or_else(extent_limit)?;
    let composite_offset = layer_mask_offset.checked_add(layer_mask).ok_or_else(extent_limit)?;
    let total_bytes = composite_offset.checked_add(composite).ok_or_else(extent_limit)?;
    Ok(PsdRawDocumentLayout { resources_offset, layer_mask_offset, composite_offset, total_bytes })
}

/// 🧱️ Framing for an RGB8 Raw document with empty resource and global mask sections.
pub struct PsdRawRgbFrames {
    prefix: [u8; 52],
    prefix_len: usize,
    before_composite: [u8; 9],
    suffix_len: usize,
    pub total_bytes: u64,
}

impl PsdRawRgbFrames {
    /// 📐️ Frames the preplanned records, channel blobs and merged RGB(A) planes.
    pub fn new(version: PsdVersion, width: u32, height: u32, alpha: bool, count: usize, record_bytes: u64, channel_bytes: u64) -> Result<Self, PsdError> {
        let wide = version == PsdVersion::Psb;
        let maximum = if wide { 300_000 } else { 30_000 };
        if width == 0 || height == 0 || width > maximum || height > maximum || (count == 0 && (record_bytes != 0 || channel_bytes != 0)) {
            return Err(PsdError::Malformed("Raw RGB document dimensions or layer extents"));
        }
        let info = raw_layer_info_framing(count, alpha, version, record_bytes, channel_bytes)?;
        let layers = layer_mask_framing(version, info.framed_bytes, 0, 0, 0)?;
        let planes = if alpha { 4_u16 } else { 3 };
        let composite = u64::from(width) * u64::from(height) * u64::from(planes) + 2;
        let document = raw_document_framing(4, layers.framed_bytes, composite)?;
        let mut prefix = [0; 52];
        prefix[..4].copy_from_slice(b"8BPS");
        prefix[5] = if wide { 2 } else { 1 };
        prefix[12..14].copy_from_slice(&planes.to_be_bytes());
        prefix[14..18].copy_from_slice(&height.to_be_bytes());
        prefix[18..22].copy_from_slice(&width.to_be_bytes());
        prefix[23] = 8;
        prefix[25] = PsdColorMode::Rgb.code() as u8;
        let span = if wide { 8 } else { 4 };
        let mut end = 34;
        for length in [layers.padded_body_bytes, info.padded_body_bytes] {
            prefix[end..end + span].copy_from_slice(&length.to_be_bytes()[8 - span..]);
            end += span;
        }
        if let Some(signed_count) = info.signed_layer_count {
            prefix[end..end + 2].copy_from_slice(&signed_count.to_be_bytes());
            end += 2;
        }
        let suffix_len = (info.padded_body_bytes - info.body_bytes + layers.padded_body_bytes - layers.body_bytes) as usize + 6;
        Ok(Self { prefix, prefix_len: end, before_composite: [0; 9], suffix_len, total_bytes: document.total_bytes })
    }

    /// 🧾️ Header bytes before the ordered physical layer records.
    pub fn prefix(&self) -> &[u8] { &self.prefix[..self.prefix_len] }

    /// 🪡️ Span after layer channel data, including the merged Raw compression marker.
    pub fn before_composite(&self) -> &[u8] { &self.before_composite[..self.suffix_len] }
}

/// 🧮️ Combines exact section quotes for the same document without allocating or walking content.
pub fn psd_raw_document_layout(document: &PsdDocument, resources: PsdResourcesExtent, layer_mask: PsdRawLayerMaskExtent, composite: PsdCompositeExtent) -> Result<PsdRawDocumentLayout, PsdError> {
    if resources.body_bytes % 2 != 0 || resources.body_bytes > u64::from(u32::MAX) || resources.body_bytes.checked_add(4) != Some(resources.framed_bytes) { return Err(PsdError::Malformed("the image resources extent")); }
    let field = if document.version == PsdVersion::Psb { 8 } else { 4 };
    if layer_mask.body_bytes.checked_add(layer_mask.body_bytes % 2) != Some(layer_mask.padded_body_bytes) || (document.version == PsdVersion::Psd && layer_mask.padded_body_bytes > u64::from(u32::MAX)) || layer_mask.padded_body_bytes.checked_add(field) != Some(layer_mask.framed_bytes) { return Err(PsdError::Malformed("the layer-and-mask extent")); }
    let shape = PsdCompositeShape { version: document.version, width: document.width, height: document.height, depth: document.depth, color_mode: document.color_mode, planes: document.composite.len() };
    let expected = psd_composite_shape_extent(shape, PsdCompression::Raw)?;
    if composite != expected { return Err(PsdError::Malformed("the raw composite extent")); }
    raw_document_framing(resources.framed_bytes, layer_mask.framed_bytes, composite.exact_bytes.ok_or(PsdError::Malformed("the raw composite extent"))?)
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

fn layer_record(
    writer: &mut Writer<'_>, layer: &PsdLayer, name: &str, section: Option<(u32, PsdBlend)>,
    channels: impl ExactSizeIterator<Item = i16>,
) -> Result<std::iter::StepBy<std::ops::Range<usize>>, PsdError> {
    let start = writer.out.len();
    let count = u16::try_from(channels.len()).map_err(|_| extent_limit())?;
    for value in [layer.rect.top, layer.rect.left, layer.rect.bottom, layer.rect.right] {
        writer.out.extend_from_slice(&value.to_be_bytes());
    }
    writer.u16(count);
    let span = if writer.version == PsdVersion::Psb { 8 } else { 4 };
    let first_slot = writer.out.len() + 2;
    for id in channels {
        writer.out.extend_from_slice(&id.to_be_bytes());
        writer.out.resize(writer.out.len() + span, 0);
    }
    let slots = (first_slot..first_slot + usize::from(count) * (span + 2)).step_by(span + 2);
    writer.out.extend_from_slice(b"8BIM");
    writer.out.extend_from_slice(&layer.blend.key());
    writer.out.extend_from_slice(&[layer.opacity, u8::from(layer.clipping), layer.flags, 0]);
    let extra_start = writer.out.len();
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
        let legacy = name.chars().take(255);
        let legacy_len = legacy.clone().count();
        writer.out.push(legacy_len as u8);
        writer.out.extend(legacy.map(|character| if character.is_ascii() { character as u8 } else { b'?' }));
        writer.out.resize(writer.out.len() + padded_length(legacy_len + 1, 4)? - legacy_len - 1, 0);
        let units = name.encode_utf16();
        let count = u32::try_from(units.clone().count()).map_err(|_| extent_limit())?;
        let length = usize::try_from(count).ok().and_then(|n| n.checked_mul(2)).and_then(|n| n.checked_add(4)).ok_or_else(extent_limit)?;
        let end = writer.block_prefix(b"8BIM", b"luni", padded_length(length, 4)?, 2)?;
        writer.u32(count);
        writer.out.extend(units.flat_map(u16::to_be_bytes));
        writer.out.resize(end, 0);
        if let Some((kind, blend)) = section {
            let end = writer.block_prefix(b"8BIM", b"lsct", if kind == 3 { 4 } else { 12 }, 2)?;
            writer.u32(kind);
            if kind != 3 {
                writer.out.extend_from_slice(b"8BIM");
                writer.out.extend_from_slice(&blend.key());
            }
            writer.out.resize(end, 0);
        }
        for block in layer.blocks.iter().filter(|block| !matches!(&block.key, b"luni" | b"lsct" | b"lsdk")) {
            writer.block(block, 2)?;
        }
        Ok(())
    })?;
    let expected = layer_record_extent(usize::from(count), writer.version, (writer.out.len() - extra_start) as u64)?;
    if (writer.out.len() - start) as u64 != expected { return Err(PsdError::Malformed("a layer record extent")); }
    Ok(slots)
}

/// 🌳️ One record's optional folder marker in the physical Photoshop layer stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PsdRawLayerSection {
    Folder { open: bool, blend: PsdBlend },
    Divider,
}

/// 📄️ Emits one bounded layer record with exact channel sizes and no pixel payload reads.
pub fn psd_raw_layer_record_into(
    layer: &PsdLayer, version: PsdVersion, depth: u16, section: Option<PsdRawLayerSection>,
    channels: &[PsdRawLayerChannelExtent], output: &mut Vec<u8>, maximum_record_bytes: usize,
) -> Result<usize, PsdError> {
    psd_raw_layer_record_into_named(layer, &layer.name, version, depth, section, channels, output, maximum_record_bytes)
}

/// 📇️ Emits a layer record with a borrowed name and caller-reserved output.
pub fn psd_raw_layer_record_into_named(
    layer: &PsdLayer, name: &str, version: PsdVersion, depth: u16, section: Option<PsdRawLayerSection>,
    channels: &[PsdRawLayerChannelExtent], output: &mut Vec<u8>, maximum_record_bytes: usize,
) -> Result<usize, PsdError> {
    const MAX_METADATA_BYTES: usize = 65_536;
    const MAX_CHANNELS: usize = 64;
    if !matches!(depth, 8 | 16) { return Err(PsdError::UnsupportedDepth(depth)); }
    let limit = maximum_record_bytes.min(MAX_METADATA_BYTES).min(output.capacity());
    if channels.len() > MAX_CHANNELS || layer.blocks.len() > 64 || name.len() > 4096 || layer.group.is_some() {
        return Err(PsdError::Malformed("a Raw layer record outside its metadata bounds"));
    }
    let marker = section.map(|section| match section {
        PsdRawLayerSection::Folder { open, blend } => (if open { 1 } else { 2 }, blend),
        PsdRawLayerSection::Divider => (3, PsdBlend::Normal),
    });
    let mut extra = PsdLayerExtraExtentPlan::named(layer, name, version, marker.map(|(kind, _)| kind));
    extra.advance(MAX_METADATA_BYTES)?;
    let extra = extra.extent().ok_or_else(extent_limit)?;
    let extent = layer_record_extent(channels.len(), version, extra.framed_bytes)?;
    if extent > limit as u64 {
        return Err(PsdError::Limit { what: "Raw layer record bytes", requested: extent, limit: limit as u64 });
    }
    for (index, channel) in channels.iter().enumerate() {
        let data = channel.channel_bytes.checked_sub(2).and_then(|bytes| usize::try_from(bytes).ok())
            .ok_or(PsdError::Malformed("a Raw layer channel length"))?;
        let expected = psd_raw_layer_channel_extent(layer, channel.channel_id, data, depth, version)?;
        if *channel != expected || channels[..index].iter().any(|entry| entry.channel_id == channel.channel_id) {
            return Err(PsdError::Malformed("a Raw layer channel declaration"));
        }
    }
    let mut keep_going = |_| true;
    output.clear();
    let mut writer = Writer { out: std::mem::take(output), version, sample: usize::from(depth / 8), completed: 0, total: 0, keep_going: &mut keep_going };
    let encoded = (|| {
        for (slot, channel) in layer_record(&mut writer, layer, name, marker, channels.iter().map(|channel| channel.channel_id))?.zip(channels) {
            let length = usize::try_from(channel.channel_bytes).map_err(|_| extent_limit())?;
            writer.patch(slot, version == PsdVersion::Psb, length)?;
        }
        if writer.out.len() as u64 != extent { return Err(PsdError::Malformed("a Raw layer record extent")); }
        Ok(writer.out.len())
    })();
    *output = writer.out;
    if encoded.is_err() { output.clear(); }
    encoded
}

fn layer_info(writer: &mut Writer<'_>, flat: &[Flat<'_>], merged_alpha: bool, compression: PsdCompression) -> Result<(), PsdError> {
    let info_start = writer.out.len();
    let count = i16::try_from(flat.len()).map_err(|_| PsdError::Limit { what: "layers", requested: flat.len() as u64, limit: i16::MAX as u64 })?;
    writer.u16(if merged_alpha { -count } else { count } as u16);
    let records_start = writer.out.len();
    let mut slots = Vec::new();
    for entry in flat {
        let channels = entry.layer.planes.iter().map(|plane| plane.id);
        slots.push(layer_record(writer, &entry.layer, &entry.layer.name, entry.section, channels)?);
    }
    let record_bytes = (writer.out.len() - records_start) as u64;
    let channels_start = writer.out.len();
    let wide = writer.version == PsdVersion::Psb;
    for (entry, slots) in flat.iter().zip(slots) {
        for (plane_index, (plane, slot)) in entry.layer.planes.iter().zip(slots).enumerate() {
            let rect = plane_rect(&entry.layer, plane.id)?;
            let method = if plane.data.is_empty() { PsdCompression::Raw } else { compression };
            let mut raw = if method == PsdCompression::Raw {
                Some(PsdRawLayerChannelEmitCursor::new(&entry.layer, plane_index, (writer.sample * 8) as u16, writer.version)?)
            } else {
                if plane.data.len() != expected(rect, writer.sample) { return Err(PsdError::Malformed("a channel whose length differs from its rectangle")); }
                None
            };
            let start;
            if let Some(cursor) = raw.as_mut() {
                start = writer.out.len();
                let mut chunk = [0_u8; 4096];
                loop {
                    let progress = cursor.advance(&mut chunk, 4096)?;
                    writer.out.extend_from_slice(&chunk[..progress.written_bytes]);
                    if progress.completed_row_bytes != 0 { writer.check(progress.completed_row_bytes)?; }
                    if progress.done { break; }
                }
            } else {
                let (counts, data) = writer.channel(&plane.data, rect.width() * writer.sample, method)?;
                start = writer.out.len();
                writer.u16(method.code());
                writer.out.extend_from_slice(&counts);
                writer.out.extend_from_slice(&data);
            }
            let actual = writer.out.len() - start;
            let extent = raw.as_ref().map(PsdRawLayerChannelEmitCursor::extent);
            if extent.is_some_and(|extent| extent.channel_bytes != actual as u64) { return Err(PsdError::Malformed("a raw channel extent")); }
            writer.patch(slot, wide, extent.map_or(actual, |extent| extent.channel_bytes as usize))?;
        }
    }
    if compression == PsdCompression::Raw && !flat.is_empty() {
        let extent = raw_layer_info_framing(flat.len(), merged_alpha, writer.version, record_bytes, (writer.out.len() - channels_start) as u64)?;
        if (writer.out.len() - info_start) as u64 != extent.body_bytes { return Err(PsdError::Malformed("a raw layer-info extent")); }
    }
    Ok(())
}

/// 📤️ Writes `document` as PSD or PSB. Grayscale and RGB at 8 or 16 bit are writable.
pub fn encode_psd(document: &PsdDocument, options: PsdEncodeOptions, keep_going: &mut dyn FnMut(PsdProgress) -> bool) -> Result<Vec<u8>, PsdError> {
    let mut composite = PsdCompositeExtentPlan::new(document, options.composite)?;
    composite.advance(usize::MAX)?;
    let sample = document.sample_bytes();
    let size = (document.width as usize).saturating_mul(document.height as usize).saturating_mul(sample);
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
    let resources_start = writer.out.len();
    let mut resources = PsdResourcesExtentPlan::new(&document.resources);
    loop {
        let progress = resources.advance(64)?;
        if progress.work != 0 { writer.check(0)?; }
        if progress.done { break; }
    }
    let mut resources = resources.into_emitter()?;
    let mut chunk = [0_u8; 4096];
    loop {
        let progress = resources.advance(&mut chunk, 4096)?;
        writer.out.extend_from_slice(&chunk[..progress.written_bytes]);
        if progress.written_bytes != 0 { writer.check(0)?; }
        if progress.done { break; }
    }
    let resources_bytes = (writer.out.len() - resources_start) as u64;
    let layer_mask_start = writer.out.len();
    writer.sized(wide, 2, |writer| {
        let body_start = writer.out.len();
        let deep = document.depth == 16;
        let primary_start = writer.out.len();
        writer.sized(wide, 4, |writer| if deep || flat.is_empty() { Ok(()) } else { layer_info(writer, &flat, document.merged_alpha, options.layers) })?;
        let primary = (writer.out.len() - primary_start) as u64;
        let mask = global_mask_length(document.global_mask.len())?;
        writer.u32(mask);
        writer.out.extend_from_slice(&document.global_mask);
        let synthetic_start = writer.out.len();
        if deep && !flat.is_empty() {
            writer.out.extend_from_slice(b"8BIMLr16");
            writer.sized(wide, 4, |writer| layer_info(writer, &flat, document.merged_alpha, options.layers))?;
        }
        let synthetic = (writer.out.len() - synthetic_start) as u64;
        let blocks_start = writer.out.len();
        for block in document.blocks.iter().filter(|block| include_global_block(document.depth, &block.key)) {
            writer.block(block, 4)?;
        }
        let extent = layer_mask_framing(writer.version, primary, mask, synthetic, (writer.out.len() - blocks_start) as u64)?;
        if (writer.out.len() - body_start) as u64 != extent.body_bytes { return Err(PsdError::Malformed("a layer-and-mask extent")); }
        Ok(())
    })?;
    let layer_mask_bytes = (writer.out.len() - layer_mask_start) as u64;
    let composite_start = writer.out.len();
    let row_bytes = document.width as usize * sample;
    if options.composite == PsdCompression::Raw {
        let mut cursor = composite.into_raw_emitter()?;
        let mut chunk = [0_u8; 4096];
        loop {
            let progress = cursor.advance(&mut chunk, 4096)?;
            writer.out.extend_from_slice(&chunk[..progress.written_bytes]);
            if progress.completed_row_bytes != 0 { writer.check(progress.completed_row_bytes)?; }
            if progress.done { break; }
        }
    } else if options.composite == PsdCompression::Rle {
        writer.u16(options.composite.code());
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
        writer.u16(options.composite.code());
        let (_, data) = writer.channel_planes(document.composite.iter().map(Vec::as_slice), row_bytes, options.composite)?;
        writer.out.extend(data);
    }
    if options.layers == PsdCompression::Raw && options.composite == PsdCompression::Raw {
        let layout = raw_document_framing(resources_bytes, layer_mask_bytes, (writer.out.len() - composite_start) as u64)?;
        if layout.resources_offset != resources_start as u64 || layout.layer_mask_offset != layer_mask_start as u64 || layout.composite_offset != composite_start as u64 || layout.total_bytes != writer.out.len() as u64 { return Err(PsdError::Malformed("a raw document layout")); }
    }
    (writer.keep_going)(PsdProgress { completed: total, total, done: true });
    Ok(writer.out)
}
