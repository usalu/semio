//! 🖼️ `s.stdio.semio/v1/image` → `drawing`: the picture placed as one image node on a canvas of its size, never traced.

use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_image_export::serializers::artifacts::semio::v1::document::{frame_png, still_losses};

/// 📍️ The first frame as an image element.
pub fn image_to_drawing(image: &SemioImageSnapshot) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let (width, height) = (f64::from(image.width), f64::from(image.height));
    let node = DrawNode::Image { at: SemioPoint2 { x: 0.0, y: 0.0 }, width, height, mime: "image/png".into(), bytes: frame_png(image, 0)? };
    let value = SemioDrawingSnapshot {
        canvas: DrawCanvas { width, height, background: None },
        layers: vec![DrawLayer { id: "image".into(), name: "image".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children: vec![node] } }],
        ..SemioDrawingSnapshot::default()
    };
    Ok(Noticed { value, notices: still_losses(image) })
}
