//! 📤️ `s.stdio.semio/v1/image` → `svg` (1.1): one `<image>` element holding the first frame as an
//! embedded PNG, so every pixel survives. Composes the stdio png and svg codecs.
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_svg::schema::snapshot::SvgSnapshot;
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::parse_svg_xml;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };

//#region 🔖️Serializer
/// 🖼️ Wraps an image in an SVG document of its pixel size.
pub struct SemioImageToSvg;

impl ArtifactSerializer for SemioImageToSvg {
    type From = SemioImageSnapshot;
    type Into = SvgSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut first = from.clone();
        first.frames.truncate(1);
        first.icc = None;
        let png = crate::serializers::artifacts::png::v1_2::any::SemioImageToPng::serialize(&first).await?;
        let png = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&png).map_err(|error| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("semio/image→svg: {error}"))))?;
        let (width, height) = (from.width, from.height);
        let data = semio_framework_value::bytes::encode_base64(png.as_slice());
        let text = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><image x="0" y="0" width="{width}" height="{height}" href="data:image/png;base64,{data}"/></svg>"#);
        let doc = parse_svg_xml(&text).map_err(|error| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("semio/image→svg: {error}"))))?;
        Ok(SvgSnapshot { doc, ..SvgSnapshot::default() })
    }
}
//#endregion 🔖️Serializer
