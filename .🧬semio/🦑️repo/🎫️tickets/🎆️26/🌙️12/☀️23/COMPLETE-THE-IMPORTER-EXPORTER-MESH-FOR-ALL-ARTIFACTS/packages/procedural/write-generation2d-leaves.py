"""One-shot authoring of the generation2d writer module and export/import leaves."""
import pathlib

IO = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io")
OUT = IO / "📤️export/🧵️serializers/🗿️artifacts"
IN = IO / "📥️import/🧩️deserializers/🗿️artifacts"


def put(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)


def swap(text, old, new, count=1):
    assert old in text, old[:80]
    return text.replace(old, new, count)


put(IO / "📤️export/✍️writer/🦀️.rs", '''//! ✍️ The writer contract of the export leaves: a format row, the incremental drawing writer and the one driver that runs a
//! writer to completion.

use crate::export::page::{Page, PageItem};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
pub use semio_s_artifact_stdio_semio_drawing::io::refusal::{bilingual_line, Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// ⏳️ One bounded turn of a writer.
pub enum WriterStep {
    Progress,
    Done(Noticed<ExportedFile>),
}

/// 📦️ The download payload: text, or base64 where `encoding` says so.
pub struct ExportedFile {
    pub data: String,
    pub encoding: Option<&'static str>,
}

impl ExportedFile {
    /// 🔤️ A text file.
    pub fn text(data: String) -> Self {
        Self { data, encoding: None }
    }

    /// 🔢️ A binary file.
    pub fn binary(bytes: Vec<u8>) -> Self {
        Self { data: semio_framework_io_base64::base64_standard_encode(bytes), encoding: Some("base64") }
    }

    /// 🧱️ The bytes of the file.
    pub fn into_bytes(self) -> Result<Vec<u8>, String> {
        match self.encoding {
            Some(_) => semio_framework_io_base64::base64_standard_decode(&self.data).map_err(|error| error.to_string()),
            None => Ok(self.data.into_bytes()),
        }
    }
}

/// ✍️ Writes one drawing file incrementally: every delivered scene first, then turns until the file is done.
pub trait DrawingWriter: Send {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String>;
    fn step(&mut self) -> Result<WriterStep, String>;
    /// 📏️ Bytes of the buffers the writer holds.
    fn held_bytes(&self) -> usize;
}

/// 🌱️ What a format is written from: the evaluated drawing, or the document itself.
#[derive(Clone, Copy)]
pub enum ExportSource {
    Drawing(fn() -> Box<dyn DrawingWriter>),
    Document(fn(&Generation2dSnapshot) -> Result<Noticed<ExportedFile>, String>),
}

/// 🧾️ One offered format: its argument id, file identity, English and German option label and source.
pub struct ExportFormat {
    pub id: &'static str,
    pub kind: &'static str,
    pub mime: &'static str,
    pub filename: &'static str,
    pub label: [&'static str; 2],
    pub source: ExportSource,
}

impl ExportFormat {
    /// 🖨️ The whole file of the given kernel scenes, for a drawing format.
    pub fn write_scenes(&self, scenes_json: &[String]) -> Result<Noticed<ExportedFile>, String> {
        let ExportSource::Drawing(writer) = self.source else {
            return Err(format!("{} is not written from a drawing / {} wird nicht aus einer Zeichnung geschrieben", self.id, self.id));
        };
        let mut writer = writer();
        for scene in scenes_json {
            writer.push_scene(scene)?;
        }
        loop {
            if let WriterStep::Done(file) = writer.step()? {
                return Ok(file);
            }
        }
    }

    /// 🩹️ The file of the document and what had to be adjusted to write it.
    pub fn serialize_noticed(&self, snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
        let refused = |error: String| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("generation2d→{}: {error}", self.id), semio_framework_diagnostic::TextSpan::at(1, 1));
        let file = match self.source {
            ExportSource::Drawing(_) => crate::generation2d_scenes(snapshot).and_then(|scenes| self.write_scenes(&scenes)),
            ExportSource::Document(write) => write(snapshot),
        }
        .map_err(refused)?;
        let Noticed { value, notices } = file;
        Ok(Noticed { value: value.into_bytes().map_err(refused)?, notices })
    }
}

/// 🤝️ The adjustments of the page followed by those of the codec, each code once.
pub fn merged(mut notices: Vec<Notice>, more: Vec<Notice>) -> Vec<Notice> {
    for notice in more {
        if !notices.iter().any(|held| held.code == notice.code) {
            notices.push(notice);
        }
    }
    notices
}

/// 🧱️ The writer of the formats a stdio drawing codec encodes whole: one turn builds the drawing, one turn encodes it.
pub struct PageWriter {
    page: Page,
    drawing: Option<Box<Noticed<SemioDrawingSnapshot>>>,
    done: bool,
    encode: fn(&SemioDrawingSnapshot) -> Result<Noticed<ExportedFile>, String>,
}

impl PageWriter {
    /// 🌱️ A writer that ends in `encode`.
    pub fn new(encode: fn(&SemioDrawingSnapshot) -> Result<Noticed<ExportedFile>, String>) -> Self {
        Self { page: Page::default(), drawing: None, done: false, encode }
    }
}

impl DrawingWriter for PageWriter {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String> {
        self.page.push_scene(scene_json)
    }

    fn step(&mut self) -> Result<WriterStep, String> {
        if self.done {
            return Err("the file is already written / die Datei ist bereits geschrieben".into());
        }
        let Some(drawing) = self.drawing.take() else {
            self.drawing = Some(Box::new(crate::drawing_of_page(std::mem::take(&mut self.page))?));
            return Ok(WriterStep::Progress);
        };
        self.done = true;
        let Noticed { value, notices } = *drawing;
        let file = (self.encode)(&value)?;
        Ok(WriterStep::Done(Noticed { value: file.value, notices: merged(notices, file.notices) }))
    }

    fn held_bytes(&self) -> usize {
        self.page.items.capacity() * size_of::<PageItem>()
    }
}
''')

put(IO / "📤️export/🗂️formats/🦀️.rs", '''//! 🗂️ The formats the export offers, one row of each leaf in menu order.

pub use crate::export::serializers::artifacts::dwg::v_ac1018::any::DWG_EXPORT;
pub use crate::export::serializers::artifacts::dxf::v_r12::any::DXF_EXPORT;
pub use crate::export::serializers::artifacts::json::v_rfc8259::any::JSON_EXPORT;
pub use crate::export::serializers::artifacts::pdf::v1_4::any::PDF_EXPORT;
pub use crate::export::serializers::artifacts::png::v1_2::any::PNG_EXPORT;
pub use crate::export::serializers::artifacts::svg::v1_1::any::SVG_EXPORT;
pub use crate::export::serializers::artifacts::txt::v_utf_8::any::TXT_EXPORT;
pub use crate::export::writer::{bilingual_line, DrawingWriter, ExportFormat, ExportSource, ExportedFile, Notice, Noticed, WriterStep};

/// 🗂️ The offered formats in menu order.
pub const EXPORT_FORMATS: &[ExportFormat] = &[SVG_EXPORT, PDF_EXPORT, PNG_EXPORT, DXF_EXPORT, DWG_EXPORT, JSON_EXPORT, TXT_EXPORT];
''')

FOOTER = '''/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    CONST.serialize_noticed(snapshot)
}

/// 🔢️ The file bytes.
pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}
'''


def drawing_leaf(folder, name, const, id_, kind, mime, label, doc, encode_body, uses):
    put(OUT / folder / "✳️any/🦀️.rs", f'''//! 🪄️ generation2d → {id_} — {doc}
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document.

use crate::export::writer::{{ExportFormat, ExportSource, ExportedFile, Noticed, PageWriter}};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
{uses}
/// 🧾️ The offered {name} row and its writer.
pub const {const}: ExportFormat = ExportFormat {{ id: "{id_}", kind: "{kind}", mime: "{mime}", filename: "drawing.{id_}", label: {label}, source: ExportSource::Drawing(|| Box::new(PageWriter::new(encode))) }};

fn encode(drawing: &SemioDrawingSnapshot) -> Result<Noticed<ExportedFile>, String> {{
{encode_body}
}}

''' + FOOTER.replace("CONST", const))
    put(OUT / folder / "✳️any/🟦️.ts", "export {};\n")


codec = "use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;\nuse semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting;\n"
drawing_leaf("📐️dxf/🔖️r12", "DXF", "DXF_EXPORT", "dxf", "s.stdio.dxf@r12", "image/vnd.dxf", '["DXF Drawing", "DXF-Zeichnung"]',
             "the page drawing written as DXF R12 entities by `s.stdio.semio/v1/drawing`'s export leaf.",
             "    let file = encode_drawing_reporting(drawing, SemioDrawingFormat::Dxf)?;\n    Ok(Noticed { value: ExportedFile::text(String::from_utf8(file.value).map_err(|error| error.to_string())?), notices: file.notices })", codec)
drawing_leaf("🖊️dwg/🔖️ac1018", "DWG", "DWG_EXPORT", "dwg", "s.stdio.dwg@ac1018", "image/vnd.dwg", '["DWG Drawing", "DWG-Zeichnung"]',
             "the page drawing written as a binary DWG by `s.stdio.semio/v1/drawing`'s export leaf.",
             "    let file = encode_drawing_reporting(drawing, SemioDrawingFormat::Dwg)?;\n    Ok(Noticed { value: ExportedFile::binary(file.value), notices: file.notices })", codec)
drawing_leaf("📖️pdf/🔖️1.4", "PDF", "PDF_EXPORT", "pdf", "s.stdio.pdf@1.4", "application/pdf", '["PDF Document", "PDF-Dokument"]',
             "the page drawing written as a one-page vector PDF 1.4 by `s.stdio.semio/v1/drawing`'s pdf leaf.",
             '    let file = semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(drawing, "1.4")?;\n    Ok(Noticed { value: ExportedFile::binary(file.value), notices: file.notices })', "")

put(OUT / "📷️png/🔖️1.2/✳️any/🦀️.rs", '''//! 🪄️ generation2d → png — the page drawing painted as an anti-aliased PNG raster, one node per turn.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document — there is no png import.

use crate::export::page::{Page, PageItem};
use crate::export::writer::{merged, DrawingWriter, ExportFormat, ExportSource, ExportedFile, Notice, Noticed, WriterStep};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing_png_export::{encode_raster_png, DrawingRasterizer};

/// 🧾️ The offered PNG row and its writer.
pub const PNG_EXPORT: ExportFormat = ExportFormat { id: "png", kind: "s.stdio.png@1.2", mime: "image/png", filename: "drawing.png", label: ["PNG Image", "PNG-Bild"], source: ExportSource::Drawing(|| Box::new(PngWriter::default())) };

/// ✍️ The raster writer: one turn builds the drawing, one turn per node paints, the last encodes.
#[derive(Default)]
pub struct PngWriter {
    page: Page,
    painting: Option<(Box<DrawingRasterizer>, Vec<Notice>)>,
    done: bool,
}

impl DrawingWriter for PngWriter {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String> {
        self.page.push_scene(scene_json)
    }

    fn step(&mut self) -> Result<WriterStep, String> {
        if self.done {
            return Err("the file is already written / die Datei ist bereits geschrieben".into());
        }
        let Some((mut rasterizer, notices)) = self.painting.take() else {
            let drawing = crate::drawing_of_page(std::mem::take(&mut self.page))?;
            self.painting = Some((Box::new(DrawingRasterizer::new(&drawing.value).map_err(|error| error.to_string())?), drawing.notices));
            return Ok(WriterStep::Progress);
        };
        if rasterizer.step().map_err(|error| error.to_string())? {
            self.painting = Some((rasterizer, notices));
            return Ok(WriterStep::Progress);
        }
        self.done = true;
        let raster = rasterizer.finish();
        let png = encode_raster_png(raster.value)?;
        Ok(WriterStep::Done(Noticed { value: ExportedFile::binary(png), notices: merged(notices, raster.notices) }))
    }

    fn held_bytes(&self) -> usize {
        self.page.items.capacity() * size_of::<PageItem>()
    }
}

''' + FOOTER.replace("CONST", "PNG_EXPORT"))

p = OUT / "🎨️svg/🔖️1.1/✳️any/🦀️.rs"
s = p.read_text()
s = swap(s, "use crate::export::formats::{DrawingWriter, ExportedFile, WriterStep};\nuse semio_s_artifact_stdio_semio_drawing::io::refusal::Noticed;\n", "use crate::export::writer::{DrawingWriter, ExportFormat, ExportSource, ExportedFile, Noticed, WriterStep};\n")
s = swap(s, "pub fn register() {}\n", '''/// 🧾️ The offered SVG row and its writer.
pub const SVG_EXPORT: ExportFormat = ExportFormat { id: "svg", kind: "s.stdio.svg@1.1", mime: "image/svg+xml", filename: "drawing.svg", label: ["SVG Drawing", "SVG-Zeichnung"], source: ExportSource::Drawing(|| Box::new(SvgWriter::default())) };
''')
s = swap(s, "ExportedFile { data: std::mem::take(&mut self.body), encoding: None }", "ExportedFile::text(std::mem::take(&mut self.body))")
s = s[: s.index("/// 🖨️ The whole file of the given kernel scenes.")] + '''/// 🖨️ The whole file of the given kernel scenes.
pub fn svg_of_scenes(scenes_json: &[String]) -> Result<String, String> {
    Ok(SVG_EXPORT.write_scenes(scenes_json)?.value.data)
}

''' + FOOTER.replace("CONST", "SVG_EXPORT")
p.write_text(s)

for folder, const, id_, kind, mime, label, filename, doc in [
    ("🔣️json/🔖️rfc8259", "JSON_EXPORT", "json", "s.stdio.json@rfc8259", "application/json", '["JSON Document", "JSON-Dokument"]', "generator.json", "The offered JSON row: the whole document."),
    ("🔤️txt/🔖️utf-8", "TXT_EXPORT", "txt", "s.stdio.txt@utf-8", "text/plain", '["Text Document", "Textdokument"]', "generator.txt", "The offered text row: the document's canonical DSL."),
]:
    p = OUT / folder / "✳️any/🦀️.rs"
    s = p.read_text()
    s = swap(s, "pub fn register() {}\n", f'''/// 🧾️ {doc}
pub const {const}: ExportFormat = ExportFormat {{ id: "{id_}", kind: "{kind}", mime: "{mime}", filename: "{filename}", label: {label}, source: ExportSource::Document(write) }};

fn write(snapshot: &Generation2dSnapshot) -> Result<Noticed<ExportedFile>, String> {{
    let bytes = serialize_bytes(snapshot).map_err(|error| error.to_string())?;
    Ok(Noticed::plain(ExportedFile::text(String::from_utf8(bytes).map_err(|error| error.to_string())?)))
}}
''')
    s = swap(s, "use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;\n", "use crate::export::writer::{ExportFormat, ExportSource, ExportedFile, Noticed};\nuse semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;\n")
    p.write_text(s)


def import_leaf(folder, name, doc, uses, body, tail=""):
    put(IN / folder / "✳️any/🦀️.rs", f'''//! 🪄️ generation2d ← {name} — {doc}

use semio_framework_diagnostic::notice::Noticed;
{uses}use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 🧊️ The drawing of the file and what it cannot carry.
pub fn decode_bytes(bytes: &[u8]) -> Result<Noticed<SemioDrawingSnapshot>, String> {{
{body}
}}
{tail}''')
    put(IN / folder / "✳️any/🟦️.ts", "export {};\n")


fmt = "use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;\n"
import_leaf("🎨️svg/🔖️1.1", "svg", "read by `s.stdio.semio/v1/drawing`'s import leaf.", fmt,
            "    semio_s_artifact_stdio_semio_drawing_import::decode_drawing(bytes, SemioDrawingFormat::Svg)")
import_leaf("🖊️dwg/🔖️ac1018", "dwg", "read by `s.stdio.semio/v1/drawing`'s import leaf.", fmt,
            "    semio_s_artifact_stdio_semio_drawing_import::decode_drawing(bytes, SemioDrawingFormat::Dwg)")
import_leaf("📐️dxf/🔖️r12", "dxf", "parsed by stdio dxf, placed on a page by `s.stdio.semio/v1/drawing`'s import leaf.",
            "use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;\nuse semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawNode;\n",
            '''    let document = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(&String::from_utf8_lossy(bytes))?;
    let drawing = semio_s_artifact_stdio_semio_drawing_import::deserializers::artifacts::dxf::v_r12::any::drawing_from_dxf(&document, DrawingAxis::Page);
    let drawn: usize = drawing.layers.iter().map(|layer| count(&layer.root) - 1).sum();
    let mut notices = Vec::new();
    if drawn < document.entities.len() {
        crate::import::drawing::note(&mut notices, "dxf-entities-left-out", "Block references and unsupported DXF entities are left out.", "Blockreferenzen und nicht unterstützte DXF-Elemente werden weggelassen.");
    }
    Ok(Noticed { value: drawing, notices })''',
            '''
fn count(node: &DrawNode) -> usize {
    match node {
        DrawNode::Group { children, .. } => 1 + children.iter().map(count).sum::<usize>(),
        _ => 1,
    }
}
''')
import_leaf("📖️pdf/🔖️1.4", "pdf", "the text of the page, read by `s.stdio.semio/v1/drawing`'s pdf leaf.", "",
            '''    let value = semio_s_artifact_stdio_semio_drawing_pdf_import::decode_drawing_pdf(bytes)?;
    let mut notices = Vec::new();
    crate::import::drawing::note(&mut notices, "pdf-text-only", "Only the text of a PDF page is read.", "Von einer PDF-Seite wird nur der Text gelesen.");
    Ok(Noticed { value, notices })''')

p = IO / "📥️import/🖊️drawing/🦀️.rs"
s = p.read_text()
start = s.index("    let unreadable = DrawingImportRefusal::Unreadable;\n    let mut notices")
end = s.index("fn number(value: f64")
s = s[:start] + '''    let decode = match format {
        "svg" => svg::decode_bytes,
        "dwg" => dwg::decode_bytes,
        "dxf" => dxf::decode_bytes,
        _ => pdf::decode_bytes,
    };
    let Noticed { value, notices } = decode(&bytes).map_err(DrawingImportRefusal::Unreadable)?;
    Ok((value, notices, matches!(format, "dxf" | "dwg")))
}

''' + s[end:]
s = swap(s, "fn note(notices", "/// 📝️ Adds one adjustment, each code once.\npub(crate) fn note(notices")
s = swap(s, "fn bytes_of(payload", "pub fn bytes_of(payload")
s = swap(s, "use semio_framework_diagnostic::notice::{Notice, Noticed};\n", "use crate::import::deserializers::artifacts::{dwg::v_ac1018::any as dwg, dxf::v_r12::any as dxf, pdf::v1_4::any as pdf, svg::v1_1::any as svg};\nuse semio_framework_diagnostic::notice::{Notice, Noticed};\n")
s = swap(s, "use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;\n", "")
s = swap(s, "use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;\n", "")
s = swap(s, "/// 🌱️ The leaves that add `scenes`", '''/// 📄️ A new document whose graph holds the drawing of the file, read to completion.
pub fn snapshot_of(extension: &str, bytes: &[u8]) -> Result<Noticed<Generation2dSnapshot>, DrawingImportRefusal> {
    let payload = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(bytes));
    let mut import = DrawingImport::new(&format!("drawing.{extension}"), &payload);
    let scenes = loop {
        if let Some(scenes) = import.step()? {
            break scenes;
        }
    };
    let mut snapshot = Generation2dSnapshot::default();
    for mutation in drawing_source_leaves(&snapshot.host_snapshot, scenes.value) {
        let applied = apply_generation2d_mutation(&mut snapshot, &mutation);
        mutation.retire_cold();
        applied.map_err(|messages| DrawingImportRefusal::Unreadable(messages.iter().map(|message| message.message.clone()).collect::<Vec<_>>().join(" ")))?;
    }
    Ok(Noticed { value: snapshot, notices: scenes.notices })
}

/// 🌱️ The leaves that add `scenes`''')
s = swap(s, "use semio_s_artifact_procedural_2d_model::widget_id;\n", "use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;\nuse semio_s_artifact_procedural_2d_model::widget_id;\nuse semio_s_artifact_procedural_2d_mutations::central_apply::apply_generation2d_mutation;\n")
p.write_text(s)


def mount(kind, std, path):
    return f'''            #[path = "."]
            pub mod {kind} {{
                #[path = "."]
                pub mod {std} {{
                    #[path = "."]
                    pub mod any {{
                        #[path = "{path}"]
                        mod component;
                        pub use component::*;
                    }}
                }}
            }}
'''


p = IO / "🦀️.rs"
s = p.read_text()
imports = "".join(mount(k, v, "📥️import/🧩️deserializers/🗿️artifacts/" + f + "/✳️any/🦀️.rs") for k, v, f in [("svg", "v1_1", "🎨️svg/🔖️1.1"), ("dxf", "v_r12", "📐️dxf/🔖️r12"), ("dwg", "v_ac1018", "🖊️dwg/🔖️ac1018"), ("pdf", "v1_4", "📖️pdf/🔖️1.4")])
exports = "".join(mount(k, v, "📤️export/🧵️serializers/🗿️artifacts/" + f + "/✳️any/🦀️.rs") for k, v, f in [("dwg", "v_ac1018", "🖊️dwg/🔖️ac1018"), ("pdf", "v1_4", "📖️pdf/🔖️1.4")])
head = "        pub mod artifacts {\n"
s = swap(s, head + '            #[path = "."]\n            pub mod txt {', head + imports + '            #[path = "."]\n            pub mod txt {')
s = swap(s, head + '            #[path = "."]\n            pub mod svg {', head + exports + '            #[path = "."]\n            pub mod svg {')
s = swap(s, '    #[path = "📤️export/🗂️formats/🦀️.rs"]', '    #[path = "📤️export/✍️writer/🦀️.rs"]\n    pub mod writer;\n    #[path = "📤️export/🗂️formats/🦀️.rs"]')

start = s.index("pub fn import_stdio_kinds()")
end = s.index("//#region 🎹️DerivedComposition")
s = s[:start] + '''/// 📥️ The media kinds the generation2d kind imports: its own carriers, and drawing files that become graph sources.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_procedural_2d_model::GENERATION2D_IMPORT_STDIO_KINDS
}
/// 📤️ The media kinds the generation2d kind exports to.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_procedural_2d_model::GENERATION2D_EXPORT_STDIO_KINDS
}
''' + s[end:]

DEPS = [("SVG", "svg", "1.1"), ("DXF", "dxf", "r12"), ("DWG", "dwg", "ac1018"), ("PDF", "pdf", "1.4")]
marker = 'const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };\n'
s = swap(s, marker, marker + "".join(f'    const DEP_{n}: Dialect = Dialect {{ artifact_kind: "s.stdio.{k}", standard: StandardId("{v}"), subset: SubsetId("*") }};\n' for n, k, v in DEPS))
s = swap(s, "&[DIALECT, DEP_JSON, DEP_TXT]", "&[DIALECT, DEP_JSON, DEP_TXT, DEP_SVG, DEP_DXF, DEP_DWG, DEP_PDF]")
s = swap(s, '''                }
            }
            Err(ComposeError { message: "Generation2dComposerComposition''', '''                }
                if let Some((_, extension)) = [(DEP_SVG, "svg"), (DEP_DXF, "dxf"), (DEP_DWG, "dwg"), (DEP_PDF, "pdf")].into_iter().find(|(dialect, _)| source.dialect == *dialect) {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes(),
                        AnalyzeSource::Binary(b) => b,
                    };
                    let imported = crate::import::drawing::snapshot_of(extension, bytes).map_err(|refusal| ComposeError { message: refusal.to_string(), diagnostics: Vec::new() })?;
                    let diagnostics = imported.notices.iter().map(|notice| semio_framework_diagnostic::Diagnostic { code: notice.code.clone(), severity: semio_framework_diagnostic::Severity::Warning, span: semio_framework_diagnostic::TextSpan::at(1, 1), message: format!("{} / {}", notice.text.en, notice.text.de), expected: None, scope: Default::default() }).collect();
                    return Ok(Composition { snapshot: imported.value, confidence: semio_plugin::io::Confidence::Medium, diagnostics });
                }
            }
            Err(ComposeError { message: "Generation2dComposerComposition''')


def compose(name, leaf, kind, std):
    return f'''    const EXPORT_{name}_DIALECT: Dialect = Dialect {{ artifact_kind: "s.stdio.{kind}", standard: StandardId("{std}"), subset: SubsetId("*") }};
    fn compose_export_{kind}(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {{
        Box::pin(async move {{
            let snapshot = rebuild_native_snapshot(sources).await?;
            let noticed = crate::export::serializers::artifacts::{leaf}::any::serialize_noticed(&snapshot);
            snapshot.retire_cold();
            composed(EXPORT_{name}_DIALECT, noticed.map_err(|e| ComposeError {{ message: e.to_string(), diagnostics: Vec::new() }})?)
        }})
    }}
'''


start = s.index("    // 🖊️ No `compose_export_dwg`")
end = s.index("    const EXPORT_DXF_DIALECT")
s = s[:start] + compose("DWG", "dwg::v_ac1018", "dwg", "ac1018") + compose("PDF", "pdf::v1_4", "pdf", "1.4") + s[end:]
s = swap(s, "                    ComposerEntry { writes: EXPORT_TXT_DIALECT", '''                    ComposerEntry { writes: EXPORT_DWG_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_dwg },
                    ComposerEntry { writes: EXPORT_PDF_DIALECT, reads: &[GENERATION2D_DIALECT], compose: compose_export_pdf },
                    ComposerEntry { writes: EXPORT_TXT_DIALECT''')
p.write_text(s)
