//! 🐉️ Decoder of Draco 2.2 triangle meshes as `KHR_draco_mesh_compression` stores them: metadata is skipped, the
//! sequential and edgebreaker connectivities and all attribute codings glTF encoders write are read. Every index and length
//! taken from the stream is checked, and every reservation is charged against [`DracoLimits::bytes`] first.
//!
//! @see https://google.github.io/draco/spec/
//! @see https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Khronos/KHR_draco_mesh_compression

#[path = "🧮️entropy/🦀️.rs"]
mod entropy;

#[path = "🕸️connectivity/🦀️.rs"]
mod connectivity;

#[path = "🔮️prediction/🦀️.rs"]
mod prediction;

#[path = "🧱️attributes/🦀️.rs"]
mod attributes;

use entropy::Reader;

/// 🚧️ Why a stream was not decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DracoRefusal {
    /// 🪧️ The bytes do not start like a Draco stream.
    NotDraco,
    /// 🔖️ A bitstream version other than 2.2.
    Version { major: u8, minor: u8 },
    /// 🌌️ A feature of the format this decoder does not read.
    Unsupported(&'static str),
    /// 💔️ The stream contradicts itself or ends early.
    Malformed(&'static str),
    /// 🐘️ The stream declares more than the limits allow.
    TooLarge,
    /// 🕳️ The stream has no attribute with this unique id.
    MissingAttribute(u32),
}

impl std::fmt::Display for DracoRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotDraco => formatter.write_str("draco: not a Draco stream"),
            Self::Version { major, minor } => write!(formatter, "draco: unsupported bitstream version {major}.{minor}"),
            Self::Unsupported(what) => write!(formatter, "draco: unsupported {what}"),
            Self::Malformed(what) => write!(formatter, "draco: malformed stream ({what})"),
            Self::TooLarge => formatter.write_str("draco: the mesh is larger than allowed"),
            Self::MissingAttribute(id) => write!(formatter, "draco: no attribute with unique id {id}"),
        }
    }
}

impl std::error::Error for DracoRefusal {}

/// 📏️ The most a decode may produce; `bytes` bounds the memory of the mesh and its work arrays held at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DracoLimits {
    pub triangles: usize,
    pub points: usize,
    pub bytes: usize,
}

/// 🔢️ The component type of one decoded attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DracoComponent {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
}

impl DracoComponent {
    pub fn byte_size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
        }
    }
}

/// 🧵️ One attribute of the mesh, per point and tightly packed in little-endian order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DracoAttribute {
    pub semantic: String,
    pub unique_id: u32,
    pub component: DracoComponent,
    pub components: usize,
    pub normalized: bool,
    pub values: Vec<u8>,
}

/// 🔺️ A decoded mesh: three indices per triangle and the requested attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DracoMesh {
    pub indices: Vec<u32>,
    pub points: usize,
    pub attributes: Vec<DracoAttribute>,
    /// ⛰️ The most bytes the decode held at once.
    pub peak: usize,
}

/// 💰️ The bytes a decode holds at once, against the most it may hold.
struct Budget {
    limit: usize,
    held: usize,
    peak: usize,
}

impl Budget {
    fn new(limit: usize) -> Self {
        Self { limit, held: 0, peak: 0 }
    }

    /// ➕️ Claims `count` elements of `size` bytes and returns the bytes claimed.
    fn charge(&mut self, count: usize, size: usize) -> Result<usize, DracoRefusal> {
        let bytes = count.checked_mul(size).filter(|bytes| *bytes <= self.limit - self.held).ok_or(DracoRefusal::TooLarge)?;
        self.held += bytes;
        self.peak = self.peak.max(self.held);
        Ok(bytes)
    }

    /// ➖️ Returns bytes whose memory was freed.
    fn release(&mut self, bytes: usize) {
        self.held = self.held.saturating_sub(bytes);
    }
}

fn skip_metadata(reader: &mut Reader<'_>, depth: usize) -> Result<(), DracoRefusal> {
    if depth > 16 {
        return Err(DracoRefusal::Malformed("metadata is nested too deeply"));
    }
    for _ in 0..reader.varint()? {
        let name = usize::from(reader.byte()?);
        reader.take(name)?;
        let length = reader.count(reader.remaining())?;
        reader.take(length)?;
    }
    for _ in 0..reader.varint()? {
        let name = usize::from(reader.byte()?);
        reader.take(name)?;
        skip_metadata(reader, depth + 1)?;
    }
    Ok(())
}

/// 🐲️ Decodes `bytes`; `attributes` is the extension's map from semantic to Draco unique id.
pub fn decode(bytes: &[u8], attributes: &[(String, u32)], limits: &DracoLimits) -> Result<DracoMesh, DracoRefusal> {
    let mut reader = Reader::new(bytes);
    if reader.take(5).ok() != Some(b"DRACO".as_slice()) {
        return Err(DracoRefusal::NotDraco);
    }
    let (major, minor) = (reader.byte()?, reader.byte()?);
    if (major, minor) != (2, 2) {
        return Err(DracoRefusal::Version { major, minor });
    }
    if reader.byte()? != 1 {
        return Err(DracoRefusal::Unsupported("point cloud"));
    }
    let method = reader.byte()?;
    let flags = reader.word()?;
    if flags & 0x8000 != 0 {
        for _ in 0..reader.varint()? {
            reader.varint()?;
            skip_metadata(&mut reader, 0)?;
        }
        skip_metadata(&mut reader, 0)?;
    }
    let mut budget = Budget::new(limits.bytes);
    let mut mesh = match method {
        0 => connectivity::sequential(&mut reader, limits, &mut budget)?,
        1 => connectivity::edgebreaker(&mut reader, limits, &mut budget)?,
        _ => return Err(DracoRefusal::Unsupported("connectivity method")),
    };
    let decoded = attributes::decode(&mut reader, &mut mesh, attributes, &mut budget)?;
    Ok(DracoMesh { indices: mesh.indices, points: mesh.points, attributes: decoded, peak: budget.peak })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
