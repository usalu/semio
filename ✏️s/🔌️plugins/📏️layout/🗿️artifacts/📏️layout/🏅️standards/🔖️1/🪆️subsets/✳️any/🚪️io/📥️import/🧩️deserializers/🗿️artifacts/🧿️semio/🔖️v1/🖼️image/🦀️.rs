//! 🖼️ The image hub into layout: one page of the picture's pixel size in points, filled by one picture frame.
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::LayoutBounds;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

use crate::import::deserializers::artifacts::semio::draft;
use crate::interchange::{loss, InterchangeDiagnostic};
use crate::routes::{self, checkpoint, outcome, unpack};

/// 📄️ The page holding the first frame of `image` and what it does not carry.
pub fn image_into_layout(image: &SemioImageSnapshot) -> Result<(LayoutSnapshot, Vec<InterchangeDiagnostic>), String> {
    let frame = image.frames.first().ok_or("layout.import.image-without-pixels")?;
    if u64::from(image.width) * u64::from(image.height) * 4 != frame.rgba8.len() as u64 {
        return Err("layout.import.image-samples".into());
    }
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: image.width, height: image.height, pixels: frame.rgba8.clone() }).map_err(|error| error.to_string())?;
    let mut doc = draft::document();
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    let mut page = draft::page(&doc, width, height)?;
    let layer = format!("layer-{}", page.id);
    draft::layer(&mut page, layer.clone(), "Content".into(), true);
    draft::image(&mut doc, &mut page, &layer, LayoutBounds { x: 0.0, y: 0.0, width, height, rotation: 0.0 }, "image/png", &png)?;
    doc.pages.push(page);
    let mut losses = Vec::new();
    for (lost, code) in [(image.frames.len() > 1, "layout.import.image-frames-dropped"), (image.icc.is_some(), "layout.import.image-profile-dropped"), (!image.metadata.is_empty(), "layout.import.image-metadata-dropped")] {
        if lost {
            losses.push(loss(code, None));
        }
    }
    Ok((draft::finish(doc)?, losses))
}

pub struct ImageIntoLayout;

impl Deserializer<LayoutSnapshot> for ImageIntoLayout {
    const FROM: Dialect = routes::IMAGE;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LayoutSnapshot> {
        checkpoint(control)?;
        let (doc, losses) = image_into_layout(&unpack(payload)?).map_err(routes::refusal)?;
        Ok(outcome(doc, losses))
    }
}
