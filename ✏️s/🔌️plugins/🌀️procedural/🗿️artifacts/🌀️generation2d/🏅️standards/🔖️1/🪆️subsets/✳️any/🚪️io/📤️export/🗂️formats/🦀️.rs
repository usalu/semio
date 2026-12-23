//! 🗂️ The formats the drawing export offers, one row each. A format earns its row once its bytes are checked against a
//! third-party reader and carry a Rust verdict.

use crate::export::page::Page;
use crate::export::serializers::artifacts::svg::v1_1::any::SvgWriter;
pub use semio_s_artifact_stdio_semio_drawing::io::refusal::{bilingual_line, Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_drawing_png_export::{encode_raster_png, DrawingRasterizer};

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

/// 🖨️ Where a page writer stands.
#[derive(Default)]
enum PageStage {
    #[default]
    Frame,
    Encode(Box<Noticed<SemioDrawingSnapshot>>),
    Paint(Box<DrawingRasterizer>, Vec<Notice>),
    Done,
}

/// ✍️ Writes one drawing file incrementally: every delivered scene first, then turns until the file is done.
pub trait DrawingWriter: Send {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String>;
    fn step(&mut self) -> Result<WriterStep, String>;
    /// 📏️ Bytes of the buffers the writer holds.
    fn held_bytes(&self) -> usize;
}

/// 🧾️ One offered format: its argument id, file identity, English and German option label and writer.
pub struct ExportFormat {
    pub id: &'static str,
    pub kind: &'static str,
    pub mime: &'static str,
    pub filename: &'static str,
    pub label: [&'static str; 2],
    pub writer: fn() -> Box<dyn DrawingWriter>,
}

/// 🎨️ SVG 1.1.
pub const SVG_EXPORT: ExportFormat = ExportFormat { id: "svg", kind: "s.stdio.svg@1.1", mime: "image/svg+xml", filename: "drawing.svg", label: ["SVG Drawing", "SVG-Zeichnung"], writer: || Box::new(SvgWriter::default()) };

/// 📄️ PDF 1.4.
pub const PDF_EXPORT: ExportFormat = ExportFormat { id: "pdf", kind: "s.stdio.pdf@1.4", mime: "application/pdf", filename: "drawing.pdf", label: ["PDF Document", "PDF-Dokument"], writer: || Box::new(PageWriter::new(None)) };

/// 🖼️ PNG 1.2.
pub const PNG_EXPORT: ExportFormat = ExportFormat { id: "png", kind: "s.stdio.png@1.2", mime: "image/png", filename: "drawing.png", label: ["PNG Image", "PNG-Bild"], writer: || Box::new(PageWriter::new(Some(SemioDrawingFormat::Png))) };

/// 📐️ DXF R12.
pub const DXF_EXPORT: ExportFormat = ExportFormat { id: "dxf", kind: "s.stdio.dxf@r12", mime: "image/vnd.dxf", filename: "drawing.dxf", label: ["DXF Drawing", "DXF-Zeichnung"], writer: || Box::new(PageWriter::new(Some(SemioDrawingFormat::Dxf))) };

/// 🗂️ The offered formats in menu order.
pub const EXPORT_FORMATS: &[ExportFormat] = &[SVG_EXPORT, PDF_EXPORT, PNG_EXPORT, DXF_EXPORT];

/// 🧱️ The writer of the formats the stdio drawing codecs encode: one turn builds the drawing, a PNG then paints one node
/// per turn, and one turn encodes the file.
pub struct PageWriter {
    format: Option<SemioDrawingFormat>,
    page: Page,
    stage: PageStage,
}

impl PageWriter {
    /// 🌱️ A writer of `format`; `None` writes PDF, which the drawing codec set of the stdio export crate does not hold.
    fn new(format: Option<SemioDrawingFormat>) -> Self {
        Self { format, page: Page::default(), stage: PageStage::Frame }
    }
}

/// 🎁️ The file bytes as a base64 download with every adjustment, those of the page first.
fn encoded(mut notices: Vec<Notice>, file: Noticed<Vec<u8>>) -> WriterStep {
    for notice in file.notices {
        if !notices.iter().any(|held| held.code == notice.code) {
            notices.push(notice);
        }
    }
    WriterStep::Done(Noticed { value: ExportedFile { data: semio_framework_io_base64::base64_standard_encode(file.value), encoding: Some("base64") }, notices })
}

impl DrawingWriter for PageWriter {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String> {
        self.page.push_scene(scene_json)
    }

    fn step(&mut self) -> Result<WriterStep, String> {
        match std::mem::take(&mut self.stage) {
            PageStage::Frame => {
                let drawing = crate::drawing_of_page(std::mem::take(&mut self.page))?;
                self.stage = match self.format {
                    Some(SemioDrawingFormat::Png) => PageStage::Paint(Box::new(DrawingRasterizer::new(&drawing.value).map_err(|error| error.to_string())?), drawing.notices),
                    _ => PageStage::Encode(Box::new(drawing)),
                };
                Ok(WriterStep::Progress)
            }
            PageStage::Paint(mut rasterizer, notices) => {
                if rasterizer.step().map_err(|error| error.to_string())? {
                    self.stage = PageStage::Paint(rasterizer, notices);
                    return Ok(WriterStep::Progress);
                }
                let raster = rasterizer.finish();
                let png = encode_raster_png(raster.value)?;
                Ok(encoded(notices, Noticed { value: png, notices: raster.notices }))
            }
            PageStage::Encode(drawing) => {
                let Noticed { value, notices } = *drawing;
                match self.format {
                    Some(format) => {
                        let file = semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting(&value, format)?;
                        let text = String::from_utf8(file.value).map_err(|error| error.to_string())?;
                        let mut notices = notices;
                        notices.extend(file.notices);
                        Ok(WriterStep::Done(Noticed { value: ExportedFile { data: text, encoding: None }, notices }))
                    }
                    None => Ok(encoded(notices, semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(&value, "1.4")?)),
                }
            }
            PageStage::Done => Err("the file is already written / die Datei ist bereits geschrieben".into()),
        }
    }

    fn held_bytes(&self) -> usize {
        self.page.items.capacity() * size_of::<crate::export::page::PageItem>()
    }
}
