//! 🚪️ IO s.note.note (1/✳️any) — `io() -> IoDeclaration` (design.md §2/§3): the native codec plus
//! every foreign hop, aggregated from the typed `Serializer<NoteSnapshot>`/`Deserializer<NoteSnapshot>`
//! leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`. Replaces the old hand-rolled
//! `ArtifactComposition`/`ComposerEntry` dispatch chain outright — all io now goes exclusively
//! through the `io_mechanism` registry (design.md rule 3).
//!
//! This root owns four native-codec facets, each relocated here verbatim from `🧬️schema/` (design.md
//! §1 CORRECTION): `📸️snapshot/📝️text` + `📸️snapshot/💾️binary` (the real `ArtifactDsl`/`ArtifactPack`
//! impls for `NoteSnapshot`), `🔺️diff/📝️text` + `🔺️diff/💾️binary`, `🧬️mutations/📝️text` +
//! `🧬️mutations/💾️binary` (the real `OpText`/`OpBinary` impls for `NoteMutation`), and
//! `💡️inferences/📝️text` + `💡️inferences/💾️binary` (declaration-only — inference values are
//! computed, never authored). Unlike the stdio/sequence pilots, this subset already carried real
//! hand-authored grammars/protocols for `document`/`op`/`diff`/`pack`/`spr` (the old artifact root's
//! `pilot_languages()`) — `NativeCodecs` below wires them in for real rather than deferring to
//! `LanguagePair{None,None}`.
//!
//! `semio_hubs` holds the edges to and from the semio document and drawing hubs.
//!
//! `note_document_bounds`/`note_document_to_svg`/`note_document_json_from_dwg` and friends below
//! (unchanged, relocated nowhere) are real domain-mapping helpers the foreign leaves in
//! `📥️import`/`📤️export` call — `note_document_to_svg` still bridges through the OLD
//! `semio_plugin::app::io_dispatch`/`ComposerEntry` mechanism to reach stdio's registered
//! semio/drawing→svg composer, because stdio's own `drawing` subset has not yet migrated onto the
//! new `io_mechanism` registry (ticket status.md wave W2, not this plugin's boundary) — a real,
//! documented cross-plugin limitation, not an oversight (see `## openQuestions`).

use crate::{NoteBlockNode, NoteTextParagraph, NoteTextRun};
use semio_hubs::note_to_drawing;
use semio_s_artifact_note_note_schema::NoteSnapshot;
use {semio_plugin::app::io_dispatch,semio_framework_artifact_reference::Dialect,semio_plugin::app::ErasedComposeSource,semio_plugin::app::IoDirection,semio_plugin::app::IoKey,semio_plugin::app::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgGeometry;
use semio_s_artifact_stdio_semio_drawing::io as semio_drawing_composer;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::write_svg_xml;
use serde_json::Value;

pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg"]
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg"]
}

#[path = "🧿️semio-hubs/🦀️.rs"]
pub mod semio_hubs;

//#region 🔖️MediaExport
pub fn note_document_bounds(document: &NoteSnapshot) -> (u32, u32) {
    let mut max_x = 1024.0_f64;
    let mut max_y = 1024.0_f64;
    for block in crate::schema::flatten_blocks(&document.blocks) {
        if !crate::schema::block_visible(block) {
            continue;
        }
        let (x, y, width, height) = match block {
            NoteBlockNode::Text { x, y, width, height, .. }
            | NoteBlockNode::Image { x, y, width, height, .. }
            | NoteBlockNode::Table { x, y, width, height, .. }
            | NoteBlockNode::Math { x, y, width, height, .. }
            | NoteBlockNode::Ink { x, y, width, height, .. }
            | NoteBlockNode::Group { x, y, width, height, .. } => (*x, *y, *width, *height),
        };
        max_x = max_x.max(x + width);
        max_y = max_y.max(y + height);
    }
    (max_x.max(1.0).round() as u32, max_y.max(1.0).round() as u32)
}

const NOTE_DRAWING_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const NOTE_SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };

/// 📌️ Registers the stdio semio/drawing subset's composer (schema descriptor + document codec +
/// validator + svg/dxf/pdf io entries) into the process-global `io` registry exactly once, so
/// `io_dispatch` below can resolve the drawing→svg bridge regardless of host-boot ordering (unit
/// tests included — nothing else in this test binary calls stdio's own `plugin()`/`register()`).
fn ensure_semio_drawing_bridge_registered() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(semio_drawing_composer::register);
}

/// 📤️ note → svg, real bridge: builds this document's `SemioDrawingSnapshot`, then dispatches it
/// through stdio's registered semio/drawing→svg composer (`io_dispatch`, never a hand-rolled SVG
/// string) to obtain a real `SvgSnapshot`, which is printed back to XML text via svg's own
/// `write_svg_xml`.
pub fn note_document_to_svg(document: &NoteSnapshot) -> Result<(String, u32, u32), String> {
    ensure_semio_drawing_bridge_registered();
    let (width, height) = note_document_bounds(document);
    let drawing = note_to_drawing(document).0;
    let drawing_bytes = <SemioDrawingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&drawing);
    let key = IoKey {
        artifact_kind: NOTE_DRAWING_DIALECT.artifact_kind.to_string(),
        standard: NOTE_DRAWING_DIALECT.standard.0.to_string(),
        subset: NOTE_DRAWING_DIALECT.subset.0.to_string(),
        direction: IoDirection::Export,
        format_kind: NOTE_SVG_DIALECT.artifact_kind.to_string(),
        format_standard: NOTE_SVG_DIALECT.standard.0.to_string(),
        format_subset: NOTE_SVG_DIALECT.subset.0.to_string(),
    };
    let sources = [ErasedComposeSource { dialect: NOTE_DRAWING_DIALECT, payload: IoPayload::Binary(drawing_bytes) }];
    let composed = ::semio_framework_async::poll::resolve_ready(io_dispatch(&key, &sources)).map_err(|error| format!("note→svg via semio/drawing bridge: {}", error.message))?;
    let svg_bytes = match composed.payload {
        IoPayload::Binary(bytes) => bytes,
        IoPayload::Text(_) => return Err("note→svg via semio/drawing bridge: expected a Binary (ArtifactPack) svg payload".into()),
    };
    let svg_snapshot = <semio_s_artifact_stdio_svg::schema::snapshot::SvgSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&svg_bytes).map_err(|error| format!("note→svg via semio/drawing bridge: decode svg snapshot: {error:?}"))?;
    Ok((write_svg_xml(&svg_snapshot.doc).map_err(|error| format!("note→svg via semio/drawing bridge: write svg: {error}"))?, width, height))
}

pub fn note_document_json_to_svg(value: &Value) -> Result<(String, u32, u32), String> {
    let document: NoteSnapshot = semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    note_document_to_svg(&document)
}
//#endregion 🔖️MediaExport

//#region 🔖️MediaImport
/// 🕳️ Not rewired onto the semio/drawing bridge (see `stdio_gaps` in the W5b ticket report): the
/// drawing subset has no dwg-format io leaf yet (only svg/dxf/pdf), and routing through the
/// DWG artifact's `dwg_drawing_to_svg` + `resolve_ready(io_dispatch(svg→drawing))` round trip would REGRESS this
/// path — `dwg_drawing_to_svg` only walks `LwPolyline` geometry (silently drops `Text` entities)
/// and `DrawNode::Text` has no font-size field to carry DWG's `height`. `ink_block_from_points`/
/// `text_block_from_dwg` below are real domain mappers over already-typed `DwgGeometry` fields
/// (not hand-rolled DWG byte manipulation — `semio_framework::dwg_from_bytes` does the actual
/// byte-level parse), kept as the honest, lossless choice until that bridge exists.
fn ink_block_from_points(ids: &mut crate::schema::NoteIdOwner, points: &[[f64; 2]]) -> NoteBlockNode {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for point in points {
        min_x = min_x.min(point[0]);
        min_y = min_y.min(point[1]);
        max_x = max_x.max(point[0]);
        max_y = max_y.max(point[1]);
    }
    let local_points = points.iter().map(|point| [point[0] - min_x, point[1] - min_y]).collect();
    NoteBlockNode::Ink {
        id: crate::schema::create_note_id(ids, "dwg-ink"),
        name: "Imported Stroke".into(),
        x: min_x,
        y: min_y,
        width: (max_x - min_x).max(1.0),
        height: (max_y - min_y).max(1.0),
        rotation: 0.0,
        visible: true,
        locked: false,
        points: local_points,
        stroke_width: 1.0,
        color: [0.0, 0.0, 0.0, 1.0],
    }
}

fn text_block_from_dwg(ids: &mut crate::schema::NoteIdOwner, at: &[f64; 3], height: f64, rotation: f64, content: &str) -> NoteBlockNode {
    let font_size = if height > 0.0 { height } else { 12.0 };
    let id = crate::schema::create_note_id(ids, "dwg-text");
    let paragraphs = vec![NoteTextParagraph { runs: vec![NoteTextRun { text: content.to_string(), bold: None, italic: None, underline: None, link: None }] }];
    NoteBlockNode::Text {
        content: crate::note_text_child_record(&id, &paragraphs),
        id,
        name: "Imported Text".into(),
        x: at[0],
        y: at[1],
        width: (content.chars().count() as f64 * font_size * 0.6).max(font_size),
        height: font_size * 1.4,
        rotation,
        visible: true,
        locked: false,
        font_size,
        font_weight: "normal".into(),
        align: "left".into(),
    }
}

pub fn note_document_json_from_dwg(drawing: &DwgDrawing) -> Result<Value, String> {
    let mut ids = crate::schema::NoteIdOwner::new(format!("dwg-import:{}", drawing.entities.len()), 0);
    let mut document = text::snapshot::empty_note_snapshot();
    document.id = crate::schema::create_note_id(&mut ids, "dwg-import");
    document.title = Some("Imported Drawing".into());
    for entity in &drawing.entities {
        match &entity.geometry {
            DwgGeometry::Line { start, end } => {
                document.blocks.push(ink_block_from_points(&mut ids, &[[start[0], start[1]], [end[0], end[1]]]));
            }
            DwgGeometry::LwPolyline { closed, vertices, .. } => {
                if vertices.len() >= 2 {
                    let mut points = vertices.clone();
                    if *closed {
                        points.push(vertices[0]);
                    }
                    document.blocks.push(ink_block_from_points(&mut ids, &points));
                }
            }
            DwgGeometry::Text { at, height, rotation, content } => {
                document.blocks.push(text_block_from_dwg(&mut ids, at, *height, *rotation, content));
            }
            _ => {}
        }
    }
    serde_json::from_str::<Value>(&semio_framework_pack_json::to_json_string(&document)).map_err(|error| error.to_string())
}
//#endregion 🔖️MediaImport

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️media/🦀️.rs"]
mod media_tests;
//#endregion 🧪️Tests

//#region 🔖️IoDeclaration
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use crate::standards::v1::subsets::any::io::semio_hubs as hubs;
    #[cfg(test)] use crate::standards::v1::subsets::any::io::binary::{diff, mutations, snapshot};
    use crate::{NoteMutation, NoteSnapshot, NOTE_DIALECT, NOTE_DOCUMENT_SCHEMA};
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    /// 🗣️ The five hand-authored `dsl::LanguageSpec`s this subset already carried before this
    /// ticket (the old artifact root's `pilot_languages()`) — `OnceLock` because `dsl::passthrough_hooks`
    /// is not `const fn` (matches the fixture's own `std1_strict_entries()` pattern,
    /// `📓️recipe-subset.md` §5 gotcha 5). Indices: 0=document 1=op 2=diff 3=pack 4=spr.
    fn languages() -> &'static [semio_framework_dsl::LanguageSpec; 5] {
        static LANGUAGES: OnceLock<[semio_framework_dsl::LanguageSpec; 5]> = OnceLock::new();
        LANGUAGES.get_or_init(|| {
            [
                semio_framework_dsl::LanguageSpec {
                    id: "note.document",
                    extension: Some("note"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("note.document"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "note.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("note.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "note.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("note.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "note.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("note.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "note.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("note.spr"),
                },
            ]
        })
    }

    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<NoteSnapshot, export::svg::v1_1::any::NoteIntoSvg>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, import::svg::v1_1::any::SvgIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, export::pdf::v1_4::base::NoteIntoPdf>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, import::pdf::v1_4::base::PdfIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, export::png::v1_2::any::NoteIntoPng>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, import::png::v1_2::any::PngIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, export::json::v_rfc8259::any::NoteIntoJson>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, import::json::v_rfc8259::any::JsonIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, export::dwg::v_ac1018::any::NoteIntoDwg>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, import::dwg::v_ac1018::any::DwgIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, export::dxf::v_r12::any::NoteIntoDxf>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, import::dxf::v_r12::any::DxfIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, hubs::NoteIntoDocument>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, hubs::DocumentIntoNote>(NOTE_DIALECT),
                    serializer_entry::<NoteSnapshot, hubs::NoteIntoDrawing>(NOTE_DIALECT),
                    deserializer_entry::<NoteSnapshot, hubs::DrawingIntoNote>(NOTE_DIALECT),
                ]
            })
            .as_slice()
    }

    let langs = languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&langs[0]), binary: Some(&langs[3]) },
            diff: LanguagePair { text: Some(&langs[2]), binary: None },
            mutations: LanguagePair { text: Some(&langs[1]), binary: Some(&langs[4]) },
            inferences: None,
            codec: store::artifact_codec::<NoteSnapshot, NoteMutation>(NOTE_DOCUMENT_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

#[cfg(test)]
#[path = "🧪️tests/🔬️pdf-page-contract/🦀️.rs"]
mod pdf_page_contract;

pub mod binary {
    pub use semio_s_artifact_note_note_kinds_catalog::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_note_note_insert_table_row::standards::v1::subsets::any::io::binary::inferences;
}

pub mod text {
    pub use semio_s_artifact_note_note_mut_family_4::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_note_note_insert_table_row::standards::v1::subsets::any::io::text::inferences;
}



#[cfg(test)]
#[path = "🧪️tests/🔬️descriptor-parity/🦀️.rs"]
mod descriptor_parity;
