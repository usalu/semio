//! 📤️ `s.stdio.semio/v1/image` → `pdf` (1.7): one page of the image's pixel size (one point per
//! pixel) painting the first frame as an 8-bit RGB image, with a soft mask when it has transparency.
//! Composes the stdio pdf codec.
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfImage, PdfOp, PdfPage, PdfSnapshot};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };

//#region 🔖️Serializer
/// 📄️ Places an image on a single PDF page.
pub struct SemioImageToPdf;

impl ArtifactSerializer for SemioImageToPdf {
    type From = SemioImageSnapshot;
    type Into = PdfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let frame = from.frames.first().ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "semio/image→pdf: no frames to export")))?;
        if from.width == 0 || from.height == 0 || frame.rgba8.len() != from.width as usize * from.height as usize * 4 {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "semio/image→pdf: frame pixel length does not match width*height*4")));
        }
        let mut image = PdfImage::rgb8("Im1", from.width, from.height, frame.rgba8.chunks_exact(4).flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect());
        let mut snapshot = PdfSnapshot::default();
        if frame.rgba8.chunks_exact(4).any(|pixel| pixel[3] != 255) {
            snapshot.images.push(PdfImage::gray8("Im1A", from.width, from.height, frame.rgba8.chunks_exact(4).map(|pixel| pixel[3]).collect()));
            image.soft_mask = Some("Im1A".into());
        }
        snapshot.images.push(image);
        let (width, height) = (f64::from(from.width), f64::from(from.height));
        let mut page = PdfPage::new(width, height);
        page.content = [PdfOp::Save, PdfOp::Transform { matrix: [width, 0.0, 0.0, height, 0.0, 0.0] }, PdfOp::PaintXObject { name: "Im1".into() }, PdfOp::Restore].into_iter().collect();
        snapshot.pages.push(page);
        Ok(snapshot)
    }
}
//#endregion 🔖️Serializer
