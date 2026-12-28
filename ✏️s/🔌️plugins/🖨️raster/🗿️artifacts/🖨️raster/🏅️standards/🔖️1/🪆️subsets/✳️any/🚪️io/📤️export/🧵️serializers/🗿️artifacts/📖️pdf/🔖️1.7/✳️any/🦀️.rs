//! 📤️ raster → pdf: one page of the canvas size (one pixel per point) painting the composite as an image XObject, its transparency as a soft mask, written by stdio's pdf encoder.
use crate::raster_composite_image;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::encode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfImage, PdfOp, PdfPage, PdfSnapshot};
pub fn register() {}

pub fn serialize_bytes(snapshot: &RasterSnapshot) -> Result<Vec<u8>, String> {
    let image = raster_composite_image(snapshot).map_err(|reason| format!("pdf export not available for this raster document: {reason}"))?;
    let rgba8 = &image.frames.first().ok_or("pdf export: the composite has no frame")?.rgba8;
    let rgb = rgba8.chunks_exact(4).flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect();
    let mut composite = PdfImage::rgb8("composite", image.width, image.height, rgb);
    let mut pdf = PdfSnapshot::default();
    if rgba8.chunks_exact(4).any(|pixel| pixel[3] != 255) {
        composite.soft_mask = Some("alpha".into());
        pdf.images.push(PdfImage::gray8("alpha", image.width, image.height, rgba8.chunks_exact(4).map(|pixel| pixel[3]).collect()));
    }
    pdf.images.push(composite);
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    let mut page = PdfPage::new(width, height);
    page.content = vec![PdfOp::Save, PdfOp::Transform { matrix: [width, 0.0, 0.0, height, 0.0, 0.0] }, PdfOp::PaintXObject { name: "composite".into() }, PdfOp::Restore].into();
    pdf.pages.push(page);
    encode_pdf(&pdf).map_err(|error| format!("{error:?}"))
}
