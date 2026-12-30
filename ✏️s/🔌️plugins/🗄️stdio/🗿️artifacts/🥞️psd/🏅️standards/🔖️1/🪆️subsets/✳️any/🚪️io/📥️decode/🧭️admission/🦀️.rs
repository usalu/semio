//! 🧭️ Zero-copy, fixed-work PSD header and counted-section admission.
use super::{PsdColorMode, PsdError, PsdLimits, PsdVersion, Reader};

/// 📋️ Validated fixed header fields.
#[derive(Clone, Copy)]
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

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
