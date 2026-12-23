//! 🧬️ The schema of a tiled image: its reference, tree entries, limits and refusals (`🔣️.json`).

/// 📐️ The side of a tile in pixels.
pub const TILE_SIDE: u32 = 128;
/// 🧊️ The side of a block in tiles.
pub const BLOCK_TILES: u32 = 16;
/// 📦️ The largest blob, and the largest stored form of one.
pub const MAXIMUM_BLOB_BYTES: usize = 65_536;
/// ↔️ The longest image side.
pub const MAXIMUM_SIDE: u32 = 16_384;
/// 🔢️ The most pixels of one image.
pub const MAXIMUM_PIXELS: u64 = 67_108_864;

/// 🔏️ The BLAKE3 digest of a blob's raw bytes.
pub type TileHash = [u8; 32];

/// 🖼️ An image as the address of its root blob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TiledImageRef {
    pub width: u32,
    pub height: u32,
    pub root: TileHash,
}

/// 🌿️ One slot of the tree: all zero bytes, one repeated pixel, or a blob (a node in the root, a tile in a node).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Empty,
    Uniform([u8; 4]),
    Blob(TileHash),
}

/// 🔲️ A rectangle of pixels, or of tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// 📊️ Work units done and in total; a unit handles one tile, node or root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub completed: usize,
    pub total: usize,
    pub done: bool,
}

/// ⛔️ Why a tiled image cannot be built or read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileError {
    /// 📐️ A side or the pixel count is outside the limits, or differs from the root's.
    Extent,
    /// 🔲️ A rectangle is empty or leaves the image.
    Region,
    /// 🧮️ A caller buffer does not hold one RGBA8 pixel per pixel.
    Samples,
    /// ⏳️ A blob is not available; the step can be repeated once it is.
    MissingBlob(TileHash),
    /// 💥️ A blob does not match its address or its length.
    CorruptBlob(TileHash),
    /// 🧩️ A blob is not a canonical tree blob or tile.
    Malformed(TileHash),
}
