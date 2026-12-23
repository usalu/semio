//! 📥️ `pdf` (1.7) → `s.stdio.semio/v1/drawing`: every page's content stream read into one layer of paths and texts
//! (y-down page points). Images, mesh shadings and patterns are reported, never invented.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;

use semio_s_artifact_stdio_semio_drawing::io::refusal::Noticed;

#[path = "🧮️interpreter/🦀️.rs"]
mod interpreter;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };

//#region 🔖️Deserializer
pub struct SemioDrawingFromPdf;

impl ArtifactDeserializer for SemioDrawingFromPdf {
    type From = PdfSnapshot;
    type Into = SemioDrawingSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        drawing_from_pdf_reporting(from).map(|drawing| drawing.value).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))
    }
}

/// 📚️ The drawing a PDF paints, with a notice for every kind of content it could not carry. The canvas is the first
/// page's; every page is one layer.
pub fn drawing_from_pdf_reporting(pdf: &PdfSnapshot) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let first = pdf.pages.first().ok_or("pdf→semio/drawing: no pages | keine Seiten")?;
    let (_, width, height) = interpreter::page_frame(first);
    let mut interpreter = interpreter::Interpreter::new(pdf);
    let layers = pdf
        .pages
        .iter()
        .enumerate()
        .map(|(index, page)| DrawLayer { id: format!("page{index}"), name: format!("page{index}"), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children: interpreter.page(page) } })
        .collect();
    let value = SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas { width, height, background: None }, styles: interpreter.styles, layers };
    Ok(Noticed { value, notices: interpreter.losses.notices() })
}
//#endregion 🔖️Deserializer

//#region 🔌️Conversion
/// 🧾️ This leaf's composer row, built once.
pub fn entries() -> &'static [semio_plugin::io::ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<semio_plugin::io::ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![semio_plugin::deserializer_entry_of::<SemioDrawingFromPdf>()]).as_slice()
}

/// 🔌️ Registers and declares the pdf → `drawing` composer row; a composition root that reads pdf names it next to the
/// subset's own import conversion.
pub const CONVERSION: semio_s_artifact_stdio_semio_base::SemioConversion = semio_s_artifact_stdio_semio_base::SemioConversion { declare, register };

fn declare(builder: semio_plugin::app::ArtifactDeclarationBuilder<semio_plugin::app::DeclarationReady>) -> semio_plugin::app::ArtifactDeclarationBuilder<semio_plugin::app::DeclarationReady> {
    static COMPOSERS: std::sync::OnceLock<Vec<semio_plugin::io::ComposerEntry>> = std::sync::OnceLock::new();
    builder.composers(semio_s_artifact_stdio_semio_base::semio_written(entries(), &COMPOSERS))
}

fn register() {
    semio_plugin::io::register_composer_entries(entries()).expect("static Stdio registration must be available and conflict-free");
}
//#endregion 🔌️Conversion

//#region 🧊️Decoding
/// 🧊️ `bytes` read as a PDF into a drawing.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_drawing_pdf(bytes: &[u8]) -> Result<SemioDrawingSnapshot, String> {
    Ok(decode_drawing_pdf_reporting(bytes)?.value)
}

/// 🧊️ [`decode_drawing_pdf`] with the notices of what was lost.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_drawing_pdf_reporting(bytes: &[u8]) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let pdf = semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf(bytes).map_err(|e| e.to_string())?;
    drawing_from_pdf_reporting(&pdf)
}
//#endregion 🧊️Decoding

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
