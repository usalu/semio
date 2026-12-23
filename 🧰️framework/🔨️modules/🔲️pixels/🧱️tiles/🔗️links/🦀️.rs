//! 🔗️ The blobs behind one blob of an image tree, so that a transfer or a store walks an image without decoding its
//! pixels: a root names nodes, a node names tiles.
use crate::schema::{Entry, TileError, TileHash, TiledImageRef};
use crate::tree::{load_node, load_root, load_tile, Grid, TileBlobs};

/// 🗺️ What a blob has to be for the image that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TileBlobKind {
    Root { width: u32, height: u32 },
    Node { width: u32, height: u32, block: u32 },
    Tile { bytes: u32 },
}

/// 🔗️ One named blob and what it has to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileLink {
    pub hash: TileHash,
    pub kind: TileBlobKind,
}

struct Single<'a> {
    hash: TileHash,
    bytes: &'a [u8],
}

impl TileBlobs for Single<'_> {
    fn get(&self, hash: &TileHash) -> Option<&[u8]> {
        (*hash == self.hash).then_some(self.bytes)
    }
    fn put(&mut self, _: TileHash, _: Vec<u8>) {}
}

/// 🌲️ The link to the root of `image`.
pub fn image_link(image: &TiledImageRef) -> TileLink {
    TileLink { hash: image.root, kind: TileBlobKind::Root { width: image.width, height: image.height } }
}

/// 🚶️ Checks that `bytes` are the blob `link` asks for and names the blobs they name, in tree order; a tile names none.
pub fn blob_links(link: &TileLink, bytes: &[u8]) -> Result<Vec<TileLink>, TileError> {
    let blob = Single { hash: link.hash, bytes };
    Ok(match link.kind {
        TileBlobKind::Root { width, height } => load_root(&blob, link.hash, Grid::new(width, height)?)?
            .into_iter()
            .enumerate()
            .filter_map(|(block, entry)| match entry {
                Entry::Blob(hash) => Some(TileLink { hash, kind: TileBlobKind::Node { width, height, block: block as u32 } }),
                _ => None,
            })
            .collect(),
        TileBlobKind::Node { width, height, block } => {
            let grid = Grid::new(width, height)?;
            if block as usize >= grid.blocks() {
                return Err(TileError::Region);
            }
            let tiles = grid.block(block as usize);
            load_node(&blob, Entry::Blob(link.hash), (tiles.width * tiles.height) as usize)?
                .into_iter()
                .enumerate()
                .filter_map(|(at, entry)| match entry {
                    Entry::Blob(hash) => {
                        let pixels = grid.tile(tiles.x + at as u32 % tiles.width, tiles.y + at as u32 / tiles.width);
                        Some(TileLink { hash, kind: TileBlobKind::Tile { bytes: pixels.width * pixels.height * 4 } })
                    }
                    _ => None,
                })
                .collect()
        }
        TileBlobKind::Tile { bytes: expected } => {
            load_tile(&blob, Entry::Blob(link.hash), expected as usize / 4)?;
            Vec::new()
        }
    })
}
