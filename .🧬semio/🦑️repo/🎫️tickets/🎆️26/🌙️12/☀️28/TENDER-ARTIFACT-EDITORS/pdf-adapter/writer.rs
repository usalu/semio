//! 📕 Tender page projection through the shared PDF writer.

mod reader;
pub use reader::{decode_tender_pdf, RecoveredTenderPdf};

use semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::{
    io::export::{embedded_map_label_font, DocumentStream, EncodeOptions},
    modules::fonts::TrueTypeFont,
    schema::snapshot::{PdfEmbeddedFile, PdfOp, PdfPage, PdfSnapshot, PdfTextString},
};
use semio_tendering::{flow_tender, PdfEditableSource, Tender};
use std::collections::BTreeMap;

const FONT: &[u8] = include_bytes!("../../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf");
const MAX_OUTPUT: usize = 16 * 1024 * 1024;

/// 📄 A prepared PDF whose chunks must be retained until completion before publication.
pub struct TenderPdf {
    writer: Option<DocumentStream>,
    pages: std::vec::IntoIter<PdfPage>,
    header: Option<Vec<u8>>,
    size: usize,
    limit: usize,
    failed: bool,
}

impl TenderPdf {
    /// 📐 Prepares a validated, bounded PDF and optional exact source attachments.
    pub fn prepare<C: FnMut() -> Result<(), String>>(doc: &Tender, german: bool, source: Option<PdfEditableSource<'_>>, max_pages: usize, limit: usize, mut checkpoint: C) -> Result<Self, String> {
        if !(1..=MAX_OUTPUT).contains(&limit) { return Err("PDF output limit".into()); }
        if source.as_ref().is_some_and(|source| !source.matches(doc)) { return Err("PDF source differs from Tender".into()); }
        checkpoint()?;
        let font = TrueTypeFont::parse(FONT)?;
        let mut glyphs = BTreeMap::new();
        let pages = flow_tender(doc, german, max_pages, |ch| {
            if ch.is_control() || !((' '..='\u{024f}').contains(&ch) || matches!(ch, '–' | '—' | '‘' | '’' | '“' | '”' | '•' | '…' | '€')) { return None; }
            let glyph = font.glyph_for_char(ch)?;
            if glyphs.insert(glyph, ch).is_some_and(|previous| previous != ch) { return None; }
            Some(font.advance_1000(glyph) * 0.012)
        }, &mut checkpoint)?;
        let content = pages.iter().flat_map(|page| &page.lines).map(|line| line.text.as_str()).collect::<String>();
        let mut pdf = PdfSnapshot::default();
        let font = embedded_map_label_font(&mut pdf, "F1", Some(&content))?;
        pdf.fonts.push(font);
        let mut pdf_pages = Vec::new();
        for source_page in pages {
            checkpoint()?;
            let mut page = PdfPage::new(595.0, 842.0);
            for line in source_page.lines {
                page.content.extend([
                    PdfOp::BeginText,
                    PdfOp::SetFont { name: "F1".into(), size: 12.0 },
                    PdfOp::MoveText { tx: line.x, ty: 842.0 - line.y - 12.0 },
                    PdfOp::ShowText { text: PdfTextString::text(line.text) },
                    PdfOp::EndText,
                ]);
            }
            pdf_pages.push(page);
        }
        if let Some(source) = source {
            for (file, description) in [(Some(source.document()), "Editable Tender"), (source.original(), "Original imported source")] {
                let Some(file) = file else { continue };
                pdf.embedded_files.push(PdfEmbeddedFile { id: file.name.into(), file_name: file.name.into(), description: Some(description.into()), mime_type: Some(file.mime.into()), data: file.bytes.to_vec(), creation_date: None, modification_date: None, relationship: Some("Source".into()), listed: true });
            }
        }
        checkpoint()?;
        let (writer, header) = DocumentStream::begin(&pdf, pdf_pages.len(), EncodeOptions::default()).map_err(|e| e.to_string())?;
        Ok(Self { writer: Some(writer), pages: pdf_pages.into_iter(), header: Some(header), size: 0, limit, failed: false })
    }

    /// 📦 Returns the next writer chunk; completion fixes the exact byte extent.
    pub fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, String> {
        if self.failed { return Err("PDF writer failed".into()); }
        let result = if let Some(header) = self.header.take() { Ok(header) }
        else if let Some(page) = self.pages.next() { self.writer.as_mut().ok_or("PDF writer finished")?.page(&page).map_err(|e| e.to_string()) }
        else if let Some(writer) = self.writer.take() { writer.finish().map_err(|e| e.to_string()) }
        else { return Ok(None); };
        let bytes = match result { Ok(bytes) => bytes, Err(error) => { self.failed = true; return Err(error); } };
        self.size = match self.size.checked_add(bytes.len()) { Some(size) if size <= self.limit => size, _ => { self.failed = true; return Err("PDF output limit".into()); } };
        Ok(Some(bytes))
    }

    /// 📏 Reports bytes already emitted; exact when `next_chunk` returns `None`.
    pub fn extent(&self) -> usize { self.size }
}
