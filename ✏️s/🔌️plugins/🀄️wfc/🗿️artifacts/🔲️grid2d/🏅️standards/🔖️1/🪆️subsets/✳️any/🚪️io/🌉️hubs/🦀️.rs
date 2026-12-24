//! 🌉️ `s.wfc.grid2d` <-> `s.stdio.semio@v1/image`: cell (x, y) is one tile-sized block, x rightwards, y downwards. An
//! export paints the pinned cells with their bitmap tiles; an imported picture becomes one pinned 1x1 tile per pixel.

use crate::{Grid2dSnapshot, WFC_GRID2D_DIALECT};
use crate::standards::v1::subsets::any::io::binary::snapshot::{decode_palette_indices, encode_palette_indices};
use crate::standards::v1::subsets::any::schema::snapshot::{WfcColor, WfcPinnedCell2d, WfcTile2d, WfcTileMedia2d, WFC_GRID2D_MAX_EXTENT};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot};
use std::collections::BTreeMap;

pub const IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };
/// 📏️ Longest side of an exported picture.
pub const PICTURE_MAXIMUM_EDGE: u32 = 4096;
/// 🎨️ Most distinct colors one import turns into tiles.
pub const PICTURE_MAXIMUM_COLORS: usize = 256;

fn refused(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}

fn lost(diagnostics: &mut Vec<Diagnostic>, code: &'static str, message: String) {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostics.push(diagnostic);
}

fn tile_pixels(media: &WfcTileMedia2d) -> Option<(u32, u32, Vec<u8>)> {
    let WfcTileMedia2d::Bitmap { width, height, palette, pixels } = media else { return None };
    let indices = decode_palette_indices(pixels);
    if *width == 0 || *height == 0 || u64::from(*width) * u64::from(*height) != indices.len() as u64 {
        return None;
    }
    let mut rgba8 = Vec::with_capacity(indices.len() * 4);
    for index in indices {
        let color = palette.get(usize::from(index))?;
        rgba8.extend([color.r, color.g, color.b, color.a].map(|channel| channel.min(255) as u8));
    }
    Some((*width, *height, rgba8))
}

/// 🖼️ Paints every pinned cell whose tile is a bitmap of the shared tile size; all other cells stay transparent.
pub fn image_of(from: &Grid2dSnapshot) -> Result<IoOutcome<SemioImageSnapshot>, IoError> {
    let tiles: BTreeMap<&str, (u32, u32, Vec<u8>)> = from.tiles.iter().filter_map(|tile| tile_pixels(&tile.media).map(|pixels| (tile.id.as_str(), pixels))).collect();
    let mut diagnostics = Vec::new();
    lost(&mut diagnostics, "wfc.grid2d.image.problem", "rules, weights, tile ids, cell size, periodicity, seed and solver are not part of a picture / Regeln, Gewichte, Kachelkennungen, Zellgröße, Periodizität, Startwert und Löser sind nicht Teil eines Bildes".into());
    let size = from.pinned.iter().filter_map(|pin| tiles.get(pin.tile_id.as_str())).map(|(width, height, _)| (*width, *height)).next().unwrap_or((1, 1));
    let (width, height) = (from.width.saturating_mul(size.0), from.height.saturating_mul(size.1));
    if width == 0 || height == 0 || width > PICTURE_MAXIMUM_EDGE || height > PICTURE_MAXIMUM_EDGE {
        return Err(refused(format!("the picture would be {width}x{height}; a side is 1..={PICTURE_MAXIMUM_EDGE} / Das Bild wäre {width}x{height}; eine Seite hat 1..={PICTURE_MAXIMUM_EDGE}")));
    }
    let mut rgba8 = vec![0u8; width as usize * height as usize * 4];
    let mut unpainted = 0u64;
    for pin in &from.pinned {
        match tiles.get(pin.tile_id.as_str()).filter(|(w, h, _)| (*w, *h) == size && pin.x < from.width && pin.y < from.height) {
            Some((_, _, block)) => {
                for row in 0..size.1 {
                    let at = ((pin.y * size.1 + row) as usize * width as usize + (pin.x * size.0) as usize) * 4;
                    let from = (row * size.0) as usize * 4;
                    rgba8[at..at + size.0 as usize * 4].copy_from_slice(&block[from..from + size.0 as usize * 4]);
                }
            }
            None => unpainted += 1,
        }
    }
    if unpainted > 0 {
        lost(&mut diagnostics, "wfc.grid2d.image.media", format!("{unpainted} pinned cells are left transparent: their tile is no bitmap of {}x{} pixels / {unpainted} festgelegte Zellen bleiben durchsichtig: ihre Kachel ist keine Bitmap mit {}x{} Pixeln", size.0, size.1, size.0, size.1));
    }
    if (from.pinned.len() as u64) < u64::from(from.width) * u64::from(from.height) || !from.masked.is_empty() || !from.restricted.is_empty() {
        lost(&mut diagnostics, "wfc.grid2d.image.open-cells", "open, masked and restricted cells look alike: transparent / Offene, maskierte und eingeschränkte Zellen sehen gleich aus: durchsichtig".into());
    }
    let image = SemioImageSnapshot { width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], ..Default::default() };
    Ok(IoOutcome { value: image, diagnostics })
}

/// 🧩️ Reads the first frame as fixed cells: one 1x1 tile per color, pinned where the pixel is not fully transparent.
pub fn grid_of(image: &SemioImageSnapshot) -> Result<IoOutcome<Grid2dSnapshot>, IoError> {
    let (width, height) = (image.width, image.height);
    if width == 0 || height == 0 || width > WFC_GRID2D_MAX_EXTENT || height > WFC_GRID2D_MAX_EXTENT {
        return Err(refused(format!("a grid is 1..={WFC_GRID2D_MAX_EXTENT} cells per side, not {width}x{height} / Ein Raster hat 1..={WFC_GRID2D_MAX_EXTENT} Zellen je Seite, nicht {width}x{height}")));
    }
    let frame = image.frames.first().ok_or_else(|| refused("the image has no frame / Das Bild hat kein Einzelbild".into()))?;
    if frame.rgba8.len() != width as usize * height as usize * 4 {
        return Err(refused("the frame does not hold width x height RGBA8 pixels / Das Einzelbild enthält nicht Breite x Höhe RGBA8-Pixel".into()));
    }
    let mut tiles = BTreeMap::new();
    let mut pinned = Vec::new();
    let mut open = false;
    for (at, pixel) in frame.rgba8.chunks_exact(4).enumerate() {
        if pixel[3] == 0 {
            open = true;
            continue;
        }
        let id = format!("color-{:02x}{:02x}{:02x}{:02x}", pixel[0], pixel[1], pixel[2], pixel[3]);
        tiles.entry(id.clone()).or_insert_with(|| WfcColor { r: pixel[0].into(), g: pixel[1].into(), b: pixel[2].into(), a: pixel[3].into() });
        if tiles.len() > PICTURE_MAXIMUM_COLORS {
            return Err(refused(format!("an import makes at most {PICTURE_MAXIMUM_COLORS} tiles / Ein Import erzeugt höchstens {PICTURE_MAXIMUM_COLORS} Kacheln")));
        }
        pinned.push(WfcPinnedCell2d { x: at as u32 % width, y: at as u32 / width, tile_id: id });
    }
    let tiles = tiles.into_iter().map(|(id, color)| WfcTile2d { id, label: None, weight: 1.0, symmetry: Default::default(), media: WfcTileMedia2d::Bitmap { width: 1, height: 1, palette: vec![color], pixels: encode_palette_indices(&[0]) } }).collect();
    let mut diagnostics = Vec::new();
    lost(&mut diagnostics, "wfc.grid2d.image.defaults", "a picture states no adjacency rules, weights, seed or solver; none are invented / Ein Bild nennt weder Nachbarschaftsregeln noch Gewichte, Startwert oder Löser; es werden keine erfunden".into());
    if open {
        lost(&mut diagnostics, "wfc.grid2d.image.transparent", "fully transparent pixels stay open cells / Völlig durchsichtige Pixel bleiben offene Zellen".into());
    }
    if image.frames.len() > 1 || image.icc.is_some() || !image.metadata.is_empty() || image.bit_depth > 8 {
        lost(&mut diagnostics, "wfc.grid2d.image.metadata", "further frames, color profile, metadata and precision beyond 8 bit are dropped / Weitere Einzelbilder, Farbprofil, Metadaten und Genauigkeit über 8 Bit entfallen".into());
    }
    Ok(IoOutcome { value: Grid2dSnapshot { width, height, tiles, pinned, ..Default::default() }, diagnostics })
}

pub struct Grid2dIntoImage;

impl Serializer<Grid2dSnapshot> for Grid2dIntoImage {
    const INTO: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Grid2dSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = image_of(from)?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}

pub struct ImageIntoGrid2d;

impl Deserializer<Grid2dSnapshot> for ImageIntoGrid2d {
    const FROM: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Grid2dSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(refused("expected an image snapshot pack / Ein Bild-Schnappschuss-Paket wurde erwartet".into())) };
        let image = <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(error.to_string()))?;
        grid_of(&image)
    }
}

/// 🧾️ The two hub rows of this artifact.
pub fn entries() -> [semio_os_kernel::io::io_mechanism::IoEntry; 2] {
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry};
    [serializer_entry::<Grid2dSnapshot, Grid2dIntoImage>(WFC_GRID2D_DIALECT), deserializer_entry::<Grid2dSnapshot, ImageIntoGrid2d>(WFC_GRID2D_DIALECT)]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
