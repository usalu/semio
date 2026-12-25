//! 🖼️ Resumable texture shrinking for mesh files: decode, area-average and encode again in the source format, one bounded
//! unit at a time. A texture already within the wanted edge keeps its bytes.

use super::{MeshTexture, MeshTextureMime};
use semio_framework_pixels::{PngScanlineDecoder, PngScanlineStep};
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{encode_png, jpeg_size, BoundedJpegEncoding, ImageRgba8};
use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::JpgStepDecoder;

/// 📐️ The offered maximal edges: action value and pixels.
pub const MESH_TEXTURE_EDGES: [(&str, u32); 3] = [("4096", 4096), ("2048", 2048), ("1024", 1024)];

/// 🔘️ The action value that keeps the texture as stored.
pub const MESH_TEXTURE_ORIGINAL: &str = "original";

const DECODE_PIXELS: u64 = 1 << 26;
const INFLATE_UNITS: usize = 1 << 16;
const JPEG_UNITS: usize = 64;
const JPEG_QUALITY: u8 = 90;
const BROKEN: &str = "the mesh texture cannot be decoded";

/// 🎚️ The edge an action value names: nothing for the stored size.
pub fn mesh_texture_edge(value: &str) -> Option<Option<u32>> {
    if value == MESH_TEXTURE_ORIGINAL {
        return Some(None);
    }
    MESH_TEXTURE_EDGES.iter().find(|(id, _)| *id == value).map(|(_, edge)| Some(*edge))
}

/// 📏️ The pixel size of a PNG or JPEG texture, read from its header.
pub fn mesh_texture_size(texture: &MeshTexture) -> Option<(u32, u32)> {
    match texture.mime {
        MeshTextureMime::Png => {
            let word = |at: usize| Some(u32::from_be_bytes(texture.bytes.get(at..at + 4)?.try_into().ok()?));
            Some((word(16)?, word(20)?))
        }
        MeshTextureMime::Jpeg => jpeg_size(&texture.bytes).ok(),
    }
}

/// 🔽️ `size` shrunk so that its long edge is at most `edge`, keeping the aspect; never enlarged.
pub fn mesh_texture_fit((width, height): (u32, u32), edge: u32) -> (u32, u32) {
    let long = width.max(height);
    if long <= edge {
        return (width, height);
    }
    let scaled = |side: u32| (u64::from(side) * u64::from(edge) / u64::from(long)).max(1) as u32;
    (scaled(width), scaled(height))
}

fn overlaps(source: u32, target: u32, at: u32) -> impl Iterator<Item = (usize, u64)> {
    let (source, target) = (u64::from(source), u64::from(target));
    let (from, to) = (u64::from(at) * source, (u64::from(at) + 1) * source);
    (from / target..to.div_ceil(target)).map(move |index| (index as usize, to.min((index + 1) * target) - from.max(index * target)))
}

fn average_row(source: &ImageRgba8, target: &mut ImageRgba8, y: u32) {
    let area = u64::from(source.width) * u64::from(source.height);
    for x in 0..target.width {
        let mut sum = [0u64; 4];
        for (row, height) in overlaps(source.height, target.height, y) {
            for (column, width) in overlaps(source.width, target.width, x) {
                let at = (row * source.width as usize + column) * 4;
                for (channel, total) in sum.iter_mut().enumerate() {
                    *total += u64::from(source.data[at + channel]) * width * height;
                }
            }
        }
        let at = (y as usize * target.width as usize + x as usize) * 4;
        for (channel, total) in sum.iter().enumerate() {
            target.data[at + channel] = ((total + area / 2) / area) as u8;
        }
    }
}

enum Phase {
    Png(Box<PngScanlineDecoder>, Vec<u8>),
    Jpeg(Box<JpgStepDecoder>),
    Average { source: ImageRgba8, target: ImageRgba8, row: u32 },
    EncodePng(ImageRgba8),
    EncodeJpeg(ImageRgba8, Box<BoundedJpegEncoding>),
    Done,
}

/// 🗜️ Shrinks one texture to a maximal edge in resumable units.
pub struct MeshTextureScaler {
    texture: MeshTexture,
    size: (u32, u32),
    target: (u32, u32),
    phase: Phase,
    done: u64,
}

impl MeshTextureScaler {
    /// 🆕️ Reads the header and plans the work.
    pub fn new(mut texture: MeshTexture, edge: u32) -> Result<Self, &'static str> {
        let size = mesh_texture_size(&texture).filter(|(width, height)| *width > 0 && *height > 0 && u64::from(*width) * u64::from(*height) <= DECODE_PIXELS).ok_or(BROKEN)?;
        let target = mesh_texture_fit(size, edge);
        let phase = if target == size {
            Phase::Done
        } else {
            match texture.mime {
                MeshTextureMime::Png => Phase::Png(Box::new(PngScanlineDecoder::from_vec(std::mem::take(&mut texture.bytes)).map_err(|_| BROKEN)?), Vec::new()),
                MeshTextureMime::Jpeg => Phase::Jpeg(Box::new(JpgStepDecoder::with_pixel_limit(&texture.bytes.as_slice(), DECODE_PIXELS).map_err(|_| BROKEN)?)),
            }
        };
        Ok(Self { texture, size, target, phase, done: 0 })
    }

    /// 📊️ Finished and planned rows.
    pub fn progress(&self) -> (u64, u64) {
        let total = u64::from(self.size.1) + 2 * u64::from(self.target.1);
        match self.phase {
            Phase::Done => (total, total),
            _ => (self.done.min(total), total),
        }
    }

    fn averaging(&self, data: Vec<u8>, (width, height): (u32, u32)) -> Result<Phase, &'static str> {
        if (width, height) != self.size || data.len() != width as usize * height as usize * 4 {
            return Err(BROKEN);
        }
        let (target_width, target_height) = self.target;
        let target = ImageRgba8 { width: target_width, height: target_height, data: vec![0; target_width as usize * target_height as usize * 4] };
        Ok(Phase::Average { source: ImageRgba8 { width, height, data }, target, row: 0 })
    }

    /// ⏭️ Performs one bounded unit and returns whether the texture is ready.
    pub fn step(&mut self) -> Result<bool, &'static str> {
        match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Png(mut decoder, mut pixels) => match decoder.step(INFLATE_UNITS).map_err(|_| BROKEN)? {
                PngScanlineStep::Pending => self.phase = Phase::Png(decoder, pixels),
                PngScanlineStep::Row(mut row) => {
                    pixels.append(&mut row);
                    self.done += 1;
                    self.phase = Phase::Png(decoder, pixels);
                }
                PngScanlineStep::Done => self.phase = self.averaging(pixels, (decoder.width(), decoder.height()))?,
            },
            Phase::Jpeg(mut decoder) => match decoder.step(&self.texture.bytes.as_slice(), JPEG_UNITS).map_err(|_| BROKEN)? {
                Some(snapshot) => {
                    self.done = u64::from(self.size.1);
                    self.phase = self.averaging(snapshot.image.pixels, (snapshot.image.width, snapshot.image.height))?;
                }
                None => self.phase = Phase::Jpeg(decoder),
            },
            Phase::Average { source, mut target, row } => {
                average_row(&source, &mut target, row);
                self.done += 1;
                self.phase = if row + 1 < target.height {
                    Phase::Average { source, target, row: row + 1 }
                } else {
                    match self.texture.mime {
                        MeshTextureMime::Png => Phase::EncodePng(target),
                        MeshTextureMime::Jpeg => {
                            let encoding = Box::new(BoundedJpegEncoding::new(target.width, target.height, JPEG_QUALITY));
                            Phase::EncodeJpeg(target, encoding)
                        }
                    }
                };
            }
            Phase::EncodePng(image) => self.texture.bytes = encode_png(&image).map_err(|_| BROKEN)?,
            Phase::EncodeJpeg(image, mut encoding) => {
                if encoding.advance(&image, JPEG_UNITS) {
                    self.texture.bytes = encoding.finish();
                } else {
                    self.phase = Phase::EncodeJpeg(image, encoding);
                }
            }
            Phase::Done => {}
        }
        Ok(matches!(self.phase, Phase::Done))
    }

    /// 🏁️ The texture once `step` returned `true`.
    pub fn finish(self) -> MeshTexture {
        self.texture
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
