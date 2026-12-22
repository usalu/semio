//! 🖼️ Bounded original RGB and alpha planes for Layout PDF image XObjects.
use semio_framework_value::ByteReadSource;

#[derive(Clone, Copy)]
pub enum RasterPlane { Rgb, Alpha }

pub fn raster_length(width: u32, height: u32, rgba: &(impl ByteReadSource + ?Sized), plane: RasterPlane) -> Result<usize, String> {
    if width == 0 || height == 0 { return Err("layout-export-pdf-raster-dimensions".into()); }
    let pixels = usize::try_from(width).ok().and_then(|width| usize::try_from(height).ok().and_then(|height| width.checked_mul(height))).ok_or("layout-export-pdf-raster-dimensions")?;
    if pixels.checked_mul(4) != Some(rgba.byte_len()) { return Err("layout-export-pdf-raster-bytes".into()); }
    pixels.checked_mul(match plane { RasterPlane::Rgb => 3, RasterPlane::Alpha => 1 }).ok_or_else(|| "layout-export-pdf-raster-bytes".into())
}

impl RasterPlane {
    pub fn rgba_offset(self, offset: usize) -> usize {
        match self { Self::Rgb => offset / 3 * 4 + offset % 3, Self::Alpha => offset * 4 + 3 }
    }
}

pub fn raster_chunk(width: u32, height: u32, rgba: &(impl ByteReadSource + ?Sized), plane: RasterPlane, cursor: usize, target: &mut [u8], depth: usize, work: &mut crate::output::OutputWork) -> Result<usize, String> {
    let length = raster_length(width, height, rgba, plane)?;
    if cursor > length || target.is_empty() || target.len() > 4096 {
        return Err("layout-export-pdf-raster-turn".into());
    }
    let take = target.len().min(length - cursor);
    if take == 0 { return Ok(0); }
    work.copy(take + size_of::<usize>() * 3, depth)?;
    for (index, byte) in target[..take].iter_mut().enumerate() {
        *byte = rgba.byte_at(plane.rgba_offset(cursor + index)).ok_or("layout-export-pdf-raster-source")?;
    }
    Ok(take)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
