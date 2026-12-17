//! 📥️ `pdf` (1.7) → `s.stdio.semio/v1/drawing` — an honestly THIN bridge, real per what
//! `PdfSnapshot` actually carries: `PdfPage::text()` is the page's own Unicode text in painting
//! order, which the pdf crate extracts from the page's typed content-stream operators. This codec
//! never interprets the path-painting operators into drawable ops, and never walks the raw,
//! undecoded object graph in `PdfSnapshot.objects` — that would be re-implementing a PDF
//! content-stream interpreter, explicitly out of scope: "zero codec reimplementation". So the real, honest
//! bridge this leaf builds is: one `DrawLayer` per PDF page, canvas from `pages[0].media_box`,
//! containing exactly one `DrawNode::Text` holding that page's whole extracted text — never
//! fabricating vector paths PDF's own typed snapshot doesn't expose.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;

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
        if from.pages.is_empty() {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "pdf→semio/drawing: no pages")));
        }
        let first = &from.pages[0];
        let canvas = DrawCanvas { width: first.media_box[2] - first.media_box[0], height: first.media_box[3] - first.media_box[1], background: None };
        let layers = from
            .pages
            .iter()
            .enumerate()
            .map(|(i, page)| {
                let height = page.media_box[3] - page.media_box[1];
                DrawLayer {
                    id: format!("page{i}"),
                    name: format!("page{i}"),
                    visible: true,
                    root: DrawNode::Group { transform: SemioTransform::identity(), children: vec![DrawNode::Text { metadata: None, value: page.text(), at: SemioPoint2 { x: 0.0, y: height }, style: None }] },
                }
            })
            .collect();
        Ok(SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas, styles: Vec::new(), layers })
    }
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
/// 🧊️ `bytes` read as a PDF into a drawing: one text layer per page.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_drawing_pdf(bytes: &[u8]) -> Result<SemioDrawingSnapshot, String> {
    use semio_plugin::ArtifactDeserializer as _;
    let pdf = semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf(bytes).map_err(|e| e.to_string())?;
    ::semio_framework_async::poll::resolve_ready(SemioDrawingFromPdf::deserialize(&pdf)).map_err(|e| e.to_string())
}
//#endregion 🧊️Decoding

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
