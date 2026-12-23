//! 🔁️ Documents (md, docx, html, pdf, txt) to bytes and back, each through the stdio codec that owns the format.

#[path = "📝️md/🦀️.rs"]
pub mod markdown;
#[path = "📜️docx/🦀️.rs"]
pub mod word;
#[path = "🌐️html/🦀️.rs"]
pub mod html;
#[path = "📖️pdf/🦀️.rs"]
pub mod pdf;
#[path = "🔤️txt/🦀️.rs"]
pub mod text;

pub use semio_s_artifact_stdio_exchange_table::{ExchangeError, Exported, Language, Loss, LossKind};
pub use semio_s_artifact_stdio_semio_document_snapshot::schema::snapshot::{DocBlock, DocImage, DocListItem, DocRun, DocStyle, DocTableCell, DocTableRow, RunStyle, SemioDocumentSnapshot, STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA};

pub use semio_s_artifact_stdio_exchange_table::Losses;
use semio_s_artifact_stdio_exchange_table::utf8;

/// 🔠️ The run font that marks inline code in every format.
pub const MONOSPACE: &str = "monospace";

/// 🗂️ The document formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentFormat {
    Md,
    Docx,
    Html,
    Pdf,
    Txt,
}

impl DocumentFormat {
    pub const ALL: [DocumentFormat; 5] = [Self::Md, Self::Docx, Self::Html, Self::Pdf, Self::Txt];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Md => "md",
            Self::Docx => "docx",
            Self::Html => "html",
            Self::Pdf => "pdf",
            Self::Txt => "txt",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Md => "text/markdown",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Html => "text/html",
            Self::Pdf => "application/pdf",
            Self::Txt => "text/plain",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        let extension = extension.trim_start_matches('.').to_ascii_lowercase();
        Self::ALL.into_iter().find(|format| format.extension() == extension || (extension == "htm" && *format == Self::Html) || (extension == "markdown" && *format == Self::Md))
    }

    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Md, _) => "Markdown",
            (Self::Docx, Language::En) => "Word document (DOCX)",
            (Self::Docx, Language::De) => "Word-Dokument (DOCX)",
            (Self::Html, Language::En) => "Web page (HTML)",
            (Self::Html, Language::De) => "Webseite (HTML)",
            (Self::Pdf, _) => "PDF",
            (Self::Txt, Language::En) => "Plain text (TXT)",
            (Self::Txt, Language::De) => "Reiner Text (TXT)",
        }
    }
}

/// 📥️ A decoded document and what could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedDocument {
    pub document: SemioDocumentSnapshot,
    pub losses: Vec<Loss>,
}

/// 📤️ Writes a document in one format.
pub fn export_document(document: &SemioDocumentSnapshot, format: DocumentFormat) -> Result<Exported, ExchangeError> {
    let mut losses = Losses::default();
    let bytes = match format {
        DocumentFormat::Md => markdown::write(document, &mut losses),
        DocumentFormat::Docx => word::write(document, &mut losses)?,
        DocumentFormat::Html => html::write(document, &mut losses),
        DocumentFormat::Pdf => pdf::write(document, &mut losses)?,
        DocumentFormat::Txt => text::write(document, &mut losses),
    };
    Ok(Exported { bytes, losses: losses.into_vec() })
}

/// 📥️ Reads a document of one format.
pub fn import_document(bytes: &[u8], format: DocumentFormat) -> Result<ImportedDocument, ExchangeError> {
    let mut losses = Losses::default();
    let mut document = match format {
        DocumentFormat::Md => markdown::read(utf8(bytes)?, &mut losses),
        DocumentFormat::Docx => word::read(bytes, &mut losses)?,
        DocumentFormat::Html => html::read(utf8(bytes)?, &mut losses)?,
        DocumentFormat::Pdf => pdf::read(bytes, &mut losses)?,
        DocumentFormat::Txt => text::read(utf8(bytes)?),
    };
    merge_blocks(&mut document.blocks);
    Ok(ImportedDocument { document, losses: losses.into_vec() })
}

/// 🧵️ Joins neighbouring runs of one style and drops empty ones.
pub fn merge_runs(runs: &[DocRun]) -> Vec<DocRun> {
    let mut merged: Vec<DocRun> = Vec::with_capacity(runs.len());
    for run in runs.iter().filter(|run| !run.text.is_empty()) {
        match merged.last_mut() {
            Some(last) if last.style == run.style => last.text.push_str(&run.text),
            _ => merged.push(run.clone()),
        }
    }
    merged
}

fn merge_blocks(blocks: &mut [DocBlock]) {
    for block in blocks {
        match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => *runs = merge_runs(runs),
            DocBlock::List { items, .. } => items.iter_mut().for_each(|item| merge_blocks(&mut item.blocks)),
            DocBlock::Table { rows } => rows.iter_mut().flat_map(|row| row.cells.iter_mut()).for_each(|cell| merge_blocks(&mut cell.blocks)),
            DocBlock::Quote { blocks } => merge_blocks(blocks),
            _ => {}
        }
    }
}

fn run_text(runs: &[DocRun]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

fn find_image<'a>(document: &'a SemioDocumentSnapshot, id: &str) -> Option<&'a DocImage> {
    document.images.iter().find(|image| image.id == id && !image.bytes.is_empty())
}

fn add_image(images: &mut Vec<DocImage>, id: &str, mime: &str, bytes: Vec<u8>) -> String {
    let mut id = if id.is_empty() { format!("image{}", images.len() + 1) } else { id.to_string() };
    let base = id.clone();
    let mut suffix = 2;
    while let Some(existing) = images.iter().find(|image| image.id == id) {
        if existing.bytes == bytes && existing.mime == mime {
            return id;
        }
        id = format!("{base}-{suffix}");
        suffix += 1;
    }
    images.push(DocImage { id: id.clone(), mime: mime.to_string(), bytes });
    id
}

fn data_uri(image: &DocImage) -> String {
    format!("data:{};base64,{}", image.mime, semio_framework_io_base64::base64_standard_encode(&image.bytes))
}

fn parse_data_uri(uri: &str) -> Option<(String, Vec<u8>)> {
    let (head, payload) = uri.strip_prefix("data:")?.split_once(',')?;
    let mime = head.strip_suffix(";base64")?;
    let payload: String = payload.chars().filter(|character| !character.is_ascii_whitespace()).collect();
    Some((mime.to_string(), semio_framework_io_base64::base64_standard_decode(payload).ok()?))
}

/// 📐️ Pixel width and height read from a PNG, JPEG or GIF header.
pub fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let header = bytes.get(16..24)?;
        return Some((u32::from_be_bytes(header[..4].try_into().ok()?), u32::from_be_bytes(header[4..].try_into().ok()?)));
    }
    if bytes.starts_with(b"GIF8") {
        let header = bytes.get(6..10)?;
        return Some((u32::from(u16::from_le_bytes([header[0], header[1]])), u32::from(u16::from_le_bytes([header[2], header[3]]))));
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut at = 2;
        while let Some(&[0xFF, marker, high, low]) = bytes.get(at..at + 4) {
            if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
                let size = bytes.get(at + 5..at + 9)?;
                return Some((u32::from(u16::from_be_bytes([size[2], size[3]])), u32::from(u16::from_be_bytes([size[0], size[1]]))));
            }
            at += 2 + usize::from(u16::from_be_bytes([high, low]));
        }
    }
    None
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
