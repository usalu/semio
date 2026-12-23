//! 🔁️ Writer files in and out: the one mapping between a writer snapshot and the document exchange model. Markdown text
//! is the markdown file verbatim, every other format is rendered from and read into the exchange document, and json is the
//! whole snapshot. What a format cannot hold comes back as a [`WriterNotice`].

use crate::{WriterSnapshot, WRITER_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_exchange_document::{export_document, import_document, DocBlock, DocRun, DocumentFormat, Language, Loss, SemioDocumentSnapshot};

pub const LANGUAGE_PLAINTEXT: &str = "plaintext";
pub const LANGUAGE_MARKDOWN: &str = "markdown";
const CODE_LANGUAGES: [&str; 2] = ["jack", "wire"];

/// 🩺️ One thing a file could not hold, in both languages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriterNotice {
    pub code: String,
    pub english: String,
    pub german: String,
}

impl WriterNotice {
    fn from_loss(loss: &Loss) -> Self {
        Self { code: loss.code().to_string(), english: loss.message(Language::En), german: loss.message(Language::De) }
    }

    fn new(code: &str, english: impl Into<String>, german: impl Into<String>) -> Self {
        Self { code: code.to_string(), english: english.into(), german: german.into() }
    }
}

fn notices_of(losses: &[Loss]) -> Vec<WriterNotice> {
    losses.iter().map(WriterNotice::from_loss).collect()
}

/// ⛔️ Why a file could not be written or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriterExchangeError(pub String);

impl std::fmt::Display for WriterExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WriterExchangeError {}

fn failure(error: impl std::fmt::Display) -> WriterExchangeError {
    WriterExchangeError(error.to_string())
}

/// 📁️ The formats a writer document is exported to and imported from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriterFileFormat {
    Docx,
    Html,
    Json,
    Md,
    Pdf,
    Txt,
}

impl WriterFileFormat {
    pub const ALL: [Self; 6] = [Self::Docx, Self::Html, Self::Json, Self::Md, Self::Pdf, Self::Txt];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Docx => "docx",
            Self::Html => "html",
            Self::Json => "json",
            Self::Md => "md",
            Self::Pdf => "pdf",
            Self::Txt => "txt",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Html => "text/html",
            Self::Json => "application/json",
            Self::Md => "text/markdown",
            Self::Pdf => "application/pdf",
            Self::Txt => "text/plain",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "docx" => Some(Self::Docx),
            "html" | "htm" => Some(Self::Html),
            "json" => Some(Self::Json),
            "md" | "markdown" => Some(Self::Md),
            "pdf" => Some(Self::Pdf),
            "txt" => Some(Self::Txt),
            _ => None,
        }
    }

    fn document_format(self) -> Option<DocumentFormat> {
        match self {
            Self::Docx => Some(DocumentFormat::Docx),
            Self::Html => Some(DocumentFormat::Html),
            Self::Md => Some(DocumentFormat::Md),
            Self::Pdf => Some(DocumentFormat::Pdf),
            Self::Txt => Some(DocumentFormat::Txt),
            Self::Json => None,
        }
    }
}

/// 📤️ One written file.
#[derive(Clone, Debug, PartialEq)]
pub struct WriterExportedFile {
    pub name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
    pub notices: Vec<WriterNotice>,
}

/// 📥️ One read file: the content and language to load, and the identity only json carries.
#[derive(Clone, Debug, PartialEq)]
pub struct WriterImportedFile {
    pub text: String,
    pub language_id: String,
    pub identity: Option<(String, String)>,
    pub notices: Vec<WriterNotice>,
}

fn parse_markdown(text: &str) -> Result<(SemioDocumentSnapshot, Vec<WriterNotice>), WriterExchangeError> {
    let imported = import_document(text.as_bytes(), DocumentFormat::Md).map_err(failure)?;
    Ok((imported.document, notices_of(&imported.losses)))
}

fn text_blocks(text: &str) -> Vec<DocBlock> {
    if text.is_empty() {
        return Vec::new();
    }
    text.split('\n').map(|line| DocBlock::Paragraph { style_id: None, runs: if line.is_empty() { Vec::new() } else { vec![DocRun::plain(line)] } }).collect()
}

/// 🧾️ The exchange document of a snapshot: parsed markdown, one code block for a code language, else one paragraph per line.
pub fn writer_document(snapshot: &WriterSnapshot) -> Result<(SemioDocumentSnapshot, Vec<WriterNotice>), WriterExchangeError> {
    let language = snapshot.language_id.as_str();
    if language == LANGUAGE_MARKDOWN {
        return parse_markdown(&snapshot.text);
    }
    let blocks = if CODE_LANGUAGES.contains(&language) { vec![DocBlock::Code { language: Some(language.to_string()), text: snapshot.text.clone() }] } else { text_blocks(&snapshot.text) };
    Ok((SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() }, Vec::new()))
}

fn plain_lines(document: &SemioDocumentSnapshot) -> Option<(Vec<String>, usize)> {
    let mut lines = Vec::new();
    let mut breaks = 0;
    for block in &document.blocks {
        match block {
            DocBlock::Paragraph { style_id: None, runs } if runs.iter().all(|run| run.style == Default::default()) => lines.push(runs.iter().map(|run| run.text.as_str()).collect()),
            DocBlock::PageBreak => breaks += 1,
            _ => return None,
        }
    }
    Some((lines, breaks))
}

/// 🌱️ The writer content of an exchange document: unstyled paragraphs stay plain text, a lone code block stays code,
/// everything with structure or formatting becomes markdown.
pub fn writer_text_from_document(document: &SemioDocumentSnapshot) -> Result<WriterImportedFile, WriterExchangeError> {
    let imported = |text: String, language_id: &str, notices: Vec<WriterNotice>| WriterImportedFile { text, language_id: language_id.to_string(), identity: None, notices };
    if let [DocBlock::Code { language, text }] = document.blocks.as_slice() {
        let known = language.as_deref().filter(|language| CODE_LANGUAGES.contains(language));
        let notices = match (language.as_deref(), known) {
            (Some(language), None) if !language.is_empty() => vec![WriterNotice::new("writer.code-language-unknown", format!("The code language \"{language}\" is not supported; the code is plain text."), format!("Die Code-Sprache \"{language}\" wird nicht unterstützt; der Code ist reiner Text."))],
            _ => Vec::new(),
        };
        return Ok(imported(text.clone(), known.unwrap_or(LANGUAGE_PLAINTEXT), notices));
    }
    if let Some((lines, breaks)) = plain_lines(document) {
        let notices = if breaks > 0 { vec![WriterNotice::new("writer.page-break-dropped", format!("{breaks} page breaks are not kept."), format!("{breaks} Seitenumbrüche werden nicht übernommen."))] } else { Vec::new() };
        return Ok(imported(lines.join("\n"), LANGUAGE_PLAINTEXT, notices));
    }
    let markdown = export_document(document, DocumentFormat::Md).map_err(failure)?;
    let text = String::from_utf8(markdown.bytes).map_err(failure)?;
    Ok(imported(text, LANGUAGE_MARKDOWN, notices_of(&markdown.losses)))
}

fn file_stem(snapshot: &WriterSnapshot) -> String {
    let stem: String = snapshot.id.chars().filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ')).collect();
    let stem = stem.trim().trim_matches('.');
    if stem.is_empty() { "document".to_string() } else { stem.to_string() }
}

fn language_notice(snapshot: &WriterSnapshot, format: WriterFileFormat) -> Option<WriterNotice> {
    let language = snapshot.language_id.as_str();
    (CODE_LANGUAGES.contains(&language) && !matches!(format, WriterFileFormat::Md | WriterFileFormat::Json))
        .then(|| WriterNotice::new("writer.code-language-dropped", format!("The code language \"{language}\" is not kept in this format."), format!("Die Code-Sprache \"{language}\" wird in diesem Format nicht gespeichert.")))
}

/// 📤️ Writes a snapshot as a file of `format`.
pub fn export_file(snapshot: &WriterSnapshot, format: WriterFileFormat) -> Result<WriterExportedFile, WriterExchangeError> {
    let verbatim = match format {
        WriterFileFormat::Md => snapshot.language_id == LANGUAGE_MARKDOWN,
        WriterFileFormat::Txt => snapshot.language_id != LANGUAGE_MARKDOWN,
        _ => false,
    };
    let mut notices: Vec<WriterNotice> = language_notice(snapshot, format).into_iter().collect();
    let bytes = if format == WriterFileFormat::Json {
        semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(snapshot))).into_bytes()
    } else if verbatim {
        snapshot.text.clone().into_bytes()
    } else {
        let target = format.document_format().ok_or_else(|| failure("no document format"))?;
        let (document, parsed) = writer_document(snapshot)?;
        let exported = export_document(&document, target).map_err(failure)?;
        notices.extend(parsed);
        notices.extend(notices_of(&exported.losses));
        exported.bytes
    };
    Ok(WriterExportedFile { name: format!("{}.{}", file_stem(snapshot), format.extension()), media_type: format.media_type(), bytes, notices })
}

fn utf8(bytes: &[u8]) -> Result<String, WriterExchangeError> {
    let text = std::str::from_utf8(bytes).map_err(|_| failure("the file is not UTF-8 text"))?;
    Ok(text.strip_prefix('\u{feff}').unwrap_or(text).to_string())
}

/// 📥️ Reads a file of `format`.
pub fn import_bytes(bytes: &[u8], format: WriterFileFormat) -> Result<WriterImportedFile, WriterExchangeError> {
    let verbatim = |text: String, language_id: &str| WriterImportedFile { text, language_id: language_id.to_string(), identity: None, notices: Vec::new() };
    match format {
        WriterFileFormat::Md => Ok(verbatim(utf8(bytes)?, LANGUAGE_MARKDOWN)),
        WriterFileFormat::Txt => Ok(verbatim(utf8(bytes)?, LANGUAGE_PLAINTEXT)),
        WriterFileFormat::Json => {
            let snapshot: WriterSnapshot = semio_framework_pack_json::from_json_str(&utf8(bytes)?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(failure)?;
            if snapshot.schema != WRITER_DOCUMENT_SCHEMA {
                return Err(failure(format!("the json is not a {WRITER_DOCUMENT_SCHEMA} document")));
            }
            Ok(WriterImportedFile { identity: Some((snapshot.id.clone(), snapshot.uri.clone())), text: snapshot.text, language_id: snapshot.language_id, notices: Vec::new() })
        }
        WriterFileFormat::Docx | WriterFileFormat::Html | WriterFileFormat::Pdf => {
            let source = format.document_format().ok_or_else(|| failure("no document format"))?;
            let read = import_document(bytes, source).map_err(failure)?;
            let mut imported = writer_text_from_document(&read.document)?;
            imported.notices.splice(0..0, notices_of(&read.losses));
            Ok(imported)
        }
    }
}

/// 📥️ Reads a file by its name's extension.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<WriterImportedFile, WriterExchangeError> {
    let format = name.rsplit_once('.').and_then(|(_, extension)| WriterFileFormat::from_extension(extension)).ok_or_else(|| failure(format!("\"{name}\" is not a docx, html, json, md, pdf or txt file")))?;
    import_bytes(bytes, format)
}

/// 🩺️ The notices as io diagnostics, for the leaves.
pub fn diagnostics(notices: &[WriterNotice]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    use semio_framework_diagnostic::{Diagnostic, FaultCode, Severity, TextSpan};
    notices.iter().map(|notice| Diagnostic { code: FaultCode::new(notice.code.clone()), severity: Severity::Warning, span: TextSpan::at(1, 1), message: notice.english.clone(), expected: None, scope: Default::default() }).collect()
}

/// ⛔️ A leaf's refusal.
pub fn io_refusal(leaf: &str, error: impl std::fmt::Display) -> semio_framework::io_schema::IoError {
    semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{leaf}: {error}")))
}

/// 📥️ A leaf's outcome: a fresh writer document named after the format it came from.
pub fn leaf_snapshot(bytes: &[u8], format: WriterFileFormat) -> Result<semio_framework::io_schema::IoOutcome<WriterSnapshot>, semio_framework::io_schema::IoError> {
    let imported = import_bytes(bytes, format).map_err(|error| io_refusal(format.extension(), error))?;
    let id = format!("{}-import", format.extension());
    let (id, uri) = imported.identity.clone().unwrap_or_else(|| (id.clone(), format!("writer://{id}")));
    let value = crate::writer_snapshot_with_text(WRITER_DOCUMENT_SCHEMA, &id, &imported.language_id, &uri, &imported.text);
    Ok(semio_framework::io_schema::IoOutcome { value, diagnostics: diagnostics(&imported.notices) })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
