//! 🖼️ Eight-bit views of decoded planes, mask coverage over a rectangle, and the guide resource.

use crate::*;

const GUIDE_RESOURCE: u16 = 1032;

/// 📏️ A guide line in document pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PsdGuide {
    pub horizontal: bool,
    pub position: f64,
}

impl PsdGuide {
    /// 🗃️ The grid-and-guides resource holding `guides`.
    pub fn resource(guides: &[PsdGuide]) -> PsdResource {
        let mut data: Vec<u8> = [1_u32, 576, 576, guides.len() as u32].iter().flat_map(|value| value.to_be_bytes()).collect();
        for guide in guides {
            data.extend(((guide.position * 32.0).round() as i32).to_be_bytes());
            data.push(u8::from(guide.horizontal));
        }
        PsdResource { signature: *b"8BIM", id: GUIDE_RESOURCE, name: Vec::new(), data }
    }
}

impl PsdDocument {
    /// 📏️ The guides of the document; a damaged tail is left out.
    pub fn guides(&self) -> Vec<PsdGuide> {
        let Some(data) = self.resource(GUIDE_RESOURCE).filter(|data| data.len() >= 16) else { return Vec::new() };
        let count = u32::from_be_bytes([data[12], data[13], data[14], data[15]]) as usize;
        data[16..].chunks_exact(5).take(count).map(|entry| PsdGuide { horizontal: entry[4] != 0, position: f64::from(i32::from_be_bytes([entry[0], entry[1], entry[2], entry[3]])) / 32.0 }).collect()
    }

    fn sample8(&self, plane: Option<&[u8]>, index: usize, absent: u8) -> u8 {
        let Some(plane) = plane else { return absent };
        if self.depth == 16 {
            plane.get(index * 2..index * 2 + 2).map_or(absent, |pair| ((u32::from(u16::from_be_bytes([pair[0], pair[1]])) * 255 + 32_767) / 65_535) as u8)
        } else {
            plane.get(index).copied().unwrap_or(absent)
        }
    }

    fn rgba8<'a>(&self, pixels: usize, colour: impl Fn(usize) -> Option<&'a [u8]>, alpha: Option<&'a [u8]>) -> Vec<u8> {
        let grey = self.color_mode == PsdColorMode::Grayscale;
        let planes = [colour(0), colour(usize::from(!grey)), colour(if grey { 0 } else { 2 })];
        let mut out = Vec::with_capacity(pixels * 4);
        for index in 0..pixels {
            out.extend(planes.map(|plane| self.sample8(plane, index, 0)));
            out.push(self.sample8(alpha, index, 255));
        }
        out
    }

    /// 🖼️ Straight RGBA8 of a layer's own rectangle.
    pub fn layer_rgba8(&self, layer: &PsdLayer) -> Vec<u8> {
        self.rgba8(layer.rect.width() * layer.rect.height(), |channel| layer.plane(channel as i16), layer.plane(-1))
    }

    /// 🖼️ Straight RGBA8 of the merged image; the first extra channel is its transparency.
    pub fn composite_rgba8(&self) -> Vec<u8> {
        let plane = |index: usize| self.composite.get(index).map(Vec::as_slice);
        self.rgba8(self.width as usize * self.height as usize, plane, plane(self.color_mode.channels()))
    }

    /// 🎭️ Coverage of a layer's mask over `bounds`, the default colour outside the mask; none without a mask.
    pub fn mask_coverage8(&self, layer: &PsdLayer, bounds: PsdRect) -> Option<Vec<u8>> {
        let mask = layer.mask.as_ref()?;
        let plane = layer.plane(-2);
        let (width, height) = (bounds.width(), bounds.height());
        let mut out = vec![mask.default_color; width.checked_mul(height)?];
        let across = mask.rect.width();
        for row in 0..height {
            let y = i64::from(bounds.top) + row as i64 - i64::from(mask.rect.top);
            for column in 0..width {
                let x = i64::from(bounds.left) + column as i64 - i64::from(mask.rect.left);
                if (0..mask.rect.height() as i64).contains(&y) && (0..across as i64).contains(&x) {
                    out[row * width + column] = self.sample8(plane, y as usize * across + x as usize, mask.default_color);
                }
            }
        }
        Some(out)
    }
}
