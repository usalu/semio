//! ✍️ The writer contract of the export leaves: a format row, the incremental drawing writer and the one driver that runs a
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
