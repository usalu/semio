//! 🫥️ The stored form of a layer that shows no image yet: one pixel everywhere. Its only blob is the root, so it is made
//! again wherever it is missing instead of being uploaded.
use crate::schema::MaterializeError;
use semio_framework_pixels_tiles::{TileHash, TileWriter, TiledImageRef, Turn};
use std::collections::BTreeMap;

/// 🧱️ The pixels a layer without an image shows, and a mask without one: nothing, and full coverage.
pub(crate) const BLANK_PIXELS: [[u8; 4]; 2] = [[0; 4], [255; 4]];

/// 🫥️ A `width × height` image of `pixel` and the blobs that hold it. Pure: the reference is usable inside a fold.
pub fn blank_image(width: u32, height: u32, pixel: [u8; 4]) -> Result<(TiledImageRef, BTreeMap<TileHash, Vec<u8>>), MaterializeError> {
    let mut writer = TileWriter::blank(width, height)?;
    let mut blobs = BTreeMap::new();
    loop {
        match writer.turn(&mut blobs)? {
            Turn::Advanced => {}
            Turn::Tile(tile) => {
                let bytes = (pixel != [0; 4]).then(|| pixel.repeat(tile.width as usize * tile.height as usize));
                writer.write(&mut blobs, bytes)?;
            }
            Turn::Done(image) => return Ok((image, blobs)),
        }
    }
}
