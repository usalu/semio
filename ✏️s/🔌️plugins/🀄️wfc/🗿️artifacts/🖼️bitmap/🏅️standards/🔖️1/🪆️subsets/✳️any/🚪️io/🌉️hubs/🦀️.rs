//! 🌉️ `s.wfc.bitmap` <-> `s.stdio.semio@v1/image`: the input sample as one RGBA8 frame, rows top-down. An imported
//! picture becomes the sample; problem settings it does not state stay at their defaults and are reported.

use crate::{BitmapSnapshot, WFC_BITMAP_DIALECT};
use crate::standards::v1::subsets::any::schema::snapshot::{BitmapColor, BitmapInput, BITMAP_MAX_EDGE, BITMAP_MAX_PALETTE};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot};

pub const IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };

fn refused(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}

fn lost(diagnostics: &mut Vec<Diagnostic>, code: &'static str, message: &str) {
    let mut diagnostic = Diagnostic::error(code, TextSpan::at(1, 1), message);
    diagnostic.severity = Severity::Warning;
    diagnostics.push(diagnostic);
}

/// 🖼️ Paints the sample's palette indices as pixels.
pub fn image_of(from: &BitmapSnapshot) -> Result<IoOutcome<SemioImageSnapshot>, IoError> {
    let input = &from.input;
    let indices = input.indices().ok_or_else(|| refused("bitmap sample pixels do not fill width x height / Die Musterpixel füllen Breite x Höhe nicht".into()))?;
    let mut rgba8 = Vec::with_capacity(indices.len() * 4);
    for &index in indices {
        let color = input.palette.get(usize::from(index)).ok_or_else(|| refused(format!("bitmap pixel names missing palette color {index} / Pixel nennt fehlende Palettenfarbe {index}")))?;
        rgba8.extend([color.r, color.g, color.b, color.a].map(|channel| channel.min(255) as u8));
    }
    let mut diagnostics = Vec::new();
    lost(&mut diagnostics, "wfc.bitmap.image.problem", "seed, solver, output size and overlapping model are not part of a picture / Startwert, Löser, Ausgabegröße und Überlappungsmodell sind nicht Teil eines Bildes");
    if !from.pinned.is_empty() || !from.restricted.is_empty() {
        lost(&mut diagnostics, "wfc.bitmap.image.pins", "pinned and restricted output pixels are dropped / Festgelegte und eingeschränkte Ausgabepixel entfallen");
    }
    let mut used = Vec::new();
    for &index in indices {
        if !used.contains(&index) {
            used.push(index);
        }
    }
    if used.len() != input.palette.len() || used.iter().enumerate().any(|(at, &index)| at != usize::from(index)) {
        lost(&mut diagnostics, "wfc.bitmap.image.palette", "palette order and unused colors are not kept in pixels / Palettenreihenfolge und ungenutzte Farben bleiben in Pixeln nicht erhalten");
    }
    let image = SemioImageSnapshot { width: input.width, height: input.height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], ..Default::default() };
    Ok(IoOutcome { value: image, diagnostics })
}

/// 🧩️ Reads the first frame as the sample; the palette lists colors in order of first appearance.
pub fn bitmap_of(image: &SemioImageSnapshot) -> Result<IoOutcome<BitmapSnapshot>, IoError> {
    let (width, height) = (image.width, image.height);
    if width == 0 || height == 0 || width > BITMAP_MAX_EDGE || height > BITMAP_MAX_EDGE {
        return Err(refused(format!("a sample is 1..={BITMAP_MAX_EDGE} pixels per side, not {width}x{height} / Ein Muster hat 1..={BITMAP_MAX_EDGE} Pixel je Seite, nicht {width}x{height}")));
    }
    let frame = image.frames.first().ok_or_else(|| refused("the image has no frame / Das Bild hat kein Einzelbild".into()))?;
    if frame.rgba8.len() != width as usize * height as usize * 4 {
        return Err(refused("the frame does not hold width x height RGBA8 pixels / Das Einzelbild enthält nicht Breite x Höhe RGBA8-Pixel".into()));
    }
    let mut palette: Vec<BitmapColor> = Vec::new();
    let mut known = std::collections::BTreeMap::new();
    let mut pixels = Vec::with_capacity(width as usize * height as usize);
    for pixel in frame.rgba8.chunks_exact(4) {
        let key = [pixel[0], pixel[1], pixel[2], pixel[3]];
        let index = match known.get(&key) {
            Some(&index) => index,
            None => {
                if palette.len() == BITMAP_MAX_PALETTE {
                    return Err(refused(format!("a sample holds at most {BITMAP_MAX_PALETTE} colors / Ein Muster hat höchstens {BITMAP_MAX_PALETTE} Farben")));
                }
                let index = palette.len() as u8;
                let [r, g, b, a] = key.map(u32::from);
                palette.push(BitmapColor { r, g, b, a });
                known.insert(key, index);
                index
            }
        };
        pixels.push(index);
    }
    let mut diagnostics = Vec::new();
    lost(&mut diagnostics, "wfc.bitmap.image.defaults", "a picture states no output size, model, seed or solver; defaults apply / Ein Bild nennt weder Ausgabegröße noch Modell, Startwert oder Löser; es gelten Vorgabewerte");
    if image.frames.len() > 1 {
        lost(&mut diagnostics, "wfc.bitmap.image.frames", "only the first frame becomes the sample / Nur das erste Einzelbild wird zum Muster");
    }
    if image.icc.is_some() || !image.metadata.is_empty() || image.bit_depth > 8 {
        lost(&mut diagnostics, "wfc.bitmap.image.metadata", "color profile, metadata and precision beyond 8 bit are dropped / Farbprofil, Metadaten und Genauigkeit über 8 Bit entfallen");
    }
    Ok(IoOutcome { value: BitmapSnapshot { input: BitmapInput { width, height, palette, pixels }, ..Default::default() }, diagnostics })
}

pub struct BitmapIntoImage;

impl Serializer<BitmapSnapshot> for BitmapIntoImage {
    const INTO: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &BitmapSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let outcome = image_of(from)?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
    }
}

pub struct ImageIntoBitmap;

impl Deserializer<BitmapSnapshot> for ImageIntoBitmap {
    const FROM: Dialect = IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<BitmapSnapshot> {
        control.checkpoint().map_err(IoError::from_value_error)?;
        let IoPayload::Binary(bytes) = payload else { return Err(refused("expected an image snapshot pack / Ein Bild-Schnappschuss-Paket wurde erwartet".into())) };
        let image = <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(error.to_string()))?;
        bitmap_of(&image)
    }
}

/// 🧾️ The two hub rows of this artifact.
pub fn entries() -> [semio_os_kernel::io::io_mechanism::IoEntry; 2] {
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry};
    [serializer_entry::<BitmapSnapshot, BitmapIntoImage>(WFC_BITMAP_DIALECT), deserializer_entry::<BitmapSnapshot, ImageIntoBitmap>(WFC_BITMAP_DIALECT)]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
