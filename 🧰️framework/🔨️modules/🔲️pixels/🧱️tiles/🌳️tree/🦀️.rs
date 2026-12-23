//! 🌳️ Tile geometry, the node and root blob codecs, canonical collapse and verified blob access.
use crate::schema::{Entry, Rect, TileError, TileHash, BLOCK_TILES, MAXIMUM_BLOB_BYTES, MAXIMUM_PIXELS, MAXIMUM_SIDE, TILE_SIDE};
use std::collections::BTreeMap;

const NODE_MAGIC: [u8; 5] = *b"SMTN\x01";
const ROOT_MAGIC: [u8; 5] = *b"SMTR\x01";
const RGBA8: u8 = 1;

/// 🗄️ Where blobs live, addressed by the BLAKE3 of their bytes.
pub trait TileBlobs {
    fn get(&self, hash: &TileHash) -> Option<&[u8]>;
    fn put(&mut self, hash: TileHash, bytes: Vec<u8>);
    /// 🔐️ Whether every blob was checked against its hash when it came in, so a read does not hash it again.
    fn verified_on_entry(&self) -> bool {
        false
    }
}

impl TileBlobs for BTreeMap<TileHash, Vec<u8>> {
    fn get(&self, hash: &TileHash) -> Option<&[u8]> {
        BTreeMap::get(self, hash).map(Vec::as_slice)
    }
    fn put(&mut self, hash: TileHash, bytes: Vec<u8>) {
        self.entry(hash).or_insert(bytes);
    }
}

/// 📐️ The tile and block layout of a `width × height` image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Grid {
    pub width: u32,
    pub height: u32,
}

impl Grid {
    pub fn new(width: u32, height: u32) -> Result<Self, TileError> {
        if width == 0 || height == 0 || width > MAXIMUM_SIDE || height > MAXIMUM_SIDE || u64::from(width) * u64::from(height) > MAXIMUM_PIXELS {
            return Err(TileError::Extent);
        }
        Ok(Self { width, height })
    }

    pub fn bytes(&self) -> usize {
        self.width as usize * self.height as usize * 4
    }

    fn tiles_across(&self) -> u32 {
        self.width.div_ceil(TILE_SIDE)
    }

    fn tiles_down(&self) -> u32 {
        self.height.div_ceil(TILE_SIDE)
    }

    fn blocks_across(&self) -> u32 {
        self.tiles_across().div_ceil(BLOCK_TILES)
    }

    pub fn blocks(&self) -> usize {
        (self.blocks_across() * self.tiles_down().div_ceil(BLOCK_TILES)) as usize
    }

    pub fn tiles(&self) -> usize {
        self.tiles_across() as usize * self.tiles_down() as usize
    }

    /// 🧊️ The tiles of `block`, in tile coordinates.
    pub fn block(&self, block: usize) -> Rect {
        let (column, row) = (block as u32 % self.blocks_across(), block as u32 / self.blocks_across());
        let (x, y) = (column * BLOCK_TILES, row * BLOCK_TILES);
        Rect { x, y, width: BLOCK_TILES.min(self.tiles_across() - x), height: BLOCK_TILES.min(self.tiles_down() - y) }
    }

    /// 🔲️ The pixels of tile `(column, row)`, clipped to the image.
    pub fn tile(&self, column: u32, row: u32) -> Rect {
        let (x, y) = (column * TILE_SIDE, row * TILE_SIDE);
        Rect { x, y, width: TILE_SIDE.min(self.width - x), height: TILE_SIDE.min(self.height - y) }
    }
}

/// ✂️ The pixels two rectangles share, `None` when they share none.
pub(crate) fn shared(left: Rect, right: Rect) -> Option<Rect> {
    let (x, y) = (left.x.max(right.x), left.y.max(right.y));
    let (end_x, end_y) = ((left.x + left.width).min(right.x + right.width), (left.y + left.height).min(right.y + right.height));
    (end_x > x && end_y > y).then(|| Rect { x, y, width: end_x - x, height: end_y - y })
}

/// 📍️ The byte offset of pixel `(x, y)` of the image in a buffer holding `rect` row by row.
pub(crate) fn offset(rect: Rect, x: u32, y: u32) -> usize {
    ((y - rect.y) as usize * rect.width as usize + (x - rect.x) as usize) * 4
}

/// 🚶️ The blocks and tiles a rectangle touches, visited block by block.
#[derive(Clone, Debug)]
pub(crate) struct Walk {
    pub blocks: Vec<usize>,
    pub at: usize,
    pub tile: usize,
    tiles: Rect,
}

impl Walk {
    pub fn new(grid: Grid, rect: Rect) -> Result<Self, TileError> {
        let inside = rect.width > 0 && rect.height > 0 && rect.x.checked_add(rect.width).is_some_and(|end| end <= grid.width) && rect.y.checked_add(rect.height).is_some_and(|end| end <= grid.height);
        if !inside {
            return Err(TileError::Region);
        }
        let (x, y) = (rect.x / TILE_SIDE, rect.y / TILE_SIDE);
        let tiles = Rect { x, y, width: (rect.x + rect.width).div_ceil(TILE_SIDE) - x, height: (rect.y + rect.height).div_ceil(TILE_SIDE) - y };
        let blocks = (0..grid.blocks()).filter(|block| shared(grid.block(*block), tiles).is_some()).collect();
        Ok(Self { blocks, at: 0, tile: 0, tiles })
    }

    pub fn tile_count(&self) -> usize {
        self.tiles.width as usize * self.tiles.height as usize
    }

    /// 🔲️ The current tile of the current block as `(column, row, index in the node)`, `None` once the block is done.
    pub fn current(&self, grid: Grid) -> Option<(u32, u32, usize)> {
        let block = grid.block(*self.blocks.get(self.at)?);
        let part = shared(block, self.tiles)?;
        if self.tile >= (part.width * part.height) as usize {
            return None;
        }
        let (column, row) = (part.x + self.tile as u32 % part.width, part.y + self.tile as u32 / part.width);
        Some((column, row, ((row - block.y) * block.width + column - block.x) as usize))
    }

    pub fn next_block(&mut self) {
        self.at += 1;
        self.tile = 0;
    }
}

/// 🫥️ The entry that stands for a tile without a blob, `None` when its pixels differ.
pub(crate) fn uniform(tile: &[u8]) -> Option<Entry> {
    let first: [u8; 4] = tile.get(..4)?.try_into().ok()?;
    tile.chunks_exact(4).all(|pixel| pixel == first).then(|| if first == [0; 4] { Entry::Empty } else { Entry::Uniform(first) })
}

/// 📥️ Files `bytes` under their address.
pub(crate) fn file(blobs: &mut impl TileBlobs, bytes: Vec<u8>) -> TileHash {
    let hash = *semio_framework_hash::hash(&bytes).as_bytes();
    blobs.put(hash, bytes);
    hash
}

/// 🌿️ The entry of one clipped tile, filing its blob when it has one.
pub(crate) fn classify(blobs: &mut impl TileBlobs, tile: Vec<u8>) -> Entry {
    uniform(&tile).unwrap_or_else(|| Entry::Blob(file(blobs, tile)))
}

fn verified<'a>(blobs: &'a impl TileBlobs, hash: &TileHash) -> Result<&'a [u8], TileError> {
    let bytes = blobs.get(hash).ok_or(TileError::MissingBlob(*hash))?;
    if bytes.len() > MAXIMUM_BLOB_BYTES || !blobs.verified_on_entry() && semio_framework_hash::hash(bytes).as_bytes() != hash {
        return Err(TileError::CorruptBlob(*hash));
    }
    Ok(bytes)
}

/// 🧩️ The bytes of a tile of `pixels` pixels behind `entry`.
pub(crate) fn load_tile(blobs: &impl TileBlobs, entry: Entry, pixels: usize) -> Result<Vec<u8>, TileError> {
    match entry {
        Entry::Empty => Ok(vec![0; pixels * 4]),
        Entry::Uniform(value) => Ok(value.repeat(pixels)),
        Entry::Blob(hash) => {
            let bytes = verified(blobs, &hash)?;
            if bytes.len() != pixels * 4 {
                return Err(TileError::CorruptBlob(hash));
            }
            if uniform(bytes).is_some() {
                return Err(TileError::Malformed(hash));
            }
            Ok(bytes.to_vec())
        }
    }
}

fn push_entries(out: &mut Vec<u8>, entries: &[Entry]) {
    for entry in entries {
        match entry {
            Entry::Empty => out.push(0),
            Entry::Uniform(value) => {
                out.push(1);
                out.extend_from_slice(value);
            }
            Entry::Blob(hash) => {
                out.push(2);
                out.extend_from_slice(hash);
            }
        }
    }
}

fn read_entries(mut bytes: &[u8], count: usize) -> Option<Vec<Entry>> {
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let (tag, rest) = bytes.split_first()?;
        let (entry, rest) = match tag {
            0 => (Entry::Empty, rest),
            1 => {
                let (value, rest) = rest.split_first_chunk::<4>()?;
                if *value == [0; 4] {
                    return None;
                }
                (Entry::Uniform(*value), rest)
            }
            2 => {
                let (hash, rest) = rest.split_first_chunk::<32>()?;
                (Entry::Blob(*hash), rest)
            }
            _ => return None,
        };
        entries.push(entry);
        bytes = rest;
    }
    bytes.is_empty().then_some(entries)
}

/// 🤏️ The one entry that replaces a whole block, `None` when the block needs a node.
pub(crate) fn collapse(entries: &[Entry]) -> Option<Entry> {
    let first = *entries.first()?;
    (!matches!(first, Entry::Blob(_)) && entries.iter().all(|entry| *entry == first)).then_some(first)
}

/// 🌿️ The root entry of a block of tile entries, filing its node when it needs one.
pub(crate) fn seal(blobs: &mut impl TileBlobs, entries: &[Entry]) -> Entry {
    collapse(entries).unwrap_or_else(|| {
        let mut bytes = NODE_MAGIC.to_vec();
        push_entries(&mut bytes, entries);
        Entry::Blob(file(blobs, bytes))
    })
}

/// 📂️ The tile entries of a block of `count` tiles behind its root entry.
pub(crate) fn load_node(blobs: &impl TileBlobs, entry: Entry, count: usize) -> Result<Vec<Entry>, TileError> {
    let Entry::Blob(hash) = entry else { return Ok(vec![entry; count]) };
    let entries = verified(blobs, &hash)?.strip_prefix(NODE_MAGIC.as_slice()).and_then(|bytes| read_entries(bytes, count));
    entries.filter(|entries| collapse(entries).is_none()).ok_or(TileError::Malformed(hash))
}

/// 🌲️ Files the root of `grid` over its block entries.
pub(crate) fn file_root(blobs: &mut impl TileBlobs, grid: Grid, entries: &[Entry]) -> TileHash {
    let mut bytes = ROOT_MAGIC.to_vec();
    bytes.extend_from_slice(&grid.width.to_le_bytes());
    bytes.extend_from_slice(&grid.height.to_le_bytes());
    bytes.push(RGBA8);
    push_entries(&mut bytes, entries);
    file(blobs, bytes)
}

/// 📂️ The block entries of the root `hash`, which must describe `grid`.
pub(crate) fn load_root(blobs: &impl TileBlobs, hash: TileHash, grid: Grid) -> Result<Vec<Entry>, TileError> {
    let body = verified(blobs, &hash)?.strip_prefix(ROOT_MAGIC.as_slice()).ok_or(TileError::Malformed(hash))?;
    let (width, body) = body.split_first_chunk::<4>().ok_or(TileError::Malformed(hash))?;
    let (height, body) = body.split_first_chunk::<4>().ok_or(TileError::Malformed(hash))?;
    let (format, body) = body.split_first().ok_or(TileError::Malformed(hash))?;
    if u32::from_le_bytes(*width) != grid.width || u32::from_le_bytes(*height) != grid.height {
        return Err(TileError::Extent);
    }
    if *format != RGBA8 {
        return Err(TileError::Malformed(hash));
    }
    read_entries(body, grid.blocks()).ok_or(TileError::Malformed(hash))
}
