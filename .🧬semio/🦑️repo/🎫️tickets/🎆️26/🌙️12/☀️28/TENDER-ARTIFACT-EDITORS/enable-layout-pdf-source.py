from pathlib import Path

editor = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
engine = editor / "⚙️engine/📤️export"

def replace(file, old, new, count=1):
    source = file.read_text()
    assert source.count(old) == count, str(file) + " " + old
    file.write_text(source.replace(old, new))

state = engine / "🏗️job-admission-and-close/🦀️.rs"
replace(state, "    pub(super) pdf_section: PdfSection,", "    pub(super) pdf_section: PdfSection,\n    pub(super) pdf_include_source: bool,")
replace(state, "            pdf_section: PdfSection::Header,", "            pdf_section: PdfSection::Header,\n            pdf_include_source: false,")
replace(engine / "📚️pages/🦀️.rs", 'impl LayoutExportJob {\n', '''impl LayoutExportJob {
    /// 📎 Includes the editable Layout snapshot as a file inside the PDF.
    pub fn with_pdf_source(mut self, include: bool) -> Self {
        self.pdf_include_source = include;
        self
    }

''')
replace(engine / "📜️export-contract-and-state/🦀️.rs", "    FormLength,\n    XrefBegin,", "    FormLength,\n    SourceBegin,\n    SourceBytes,\n    SourceEnd,\n    SourceLength,\n    SourceSpec,\n    XrefBegin,")
pdf = engine / "📕️pdf-png-and-package-encoding/🦀️.rs"
replace(pdf, "    pub(super) fn begin_pdf(&mut self,work:&mut OutputWork) -> Result<(), String> {\n", '''    pub(super) fn begin_pdf(&mut self,work:&mut OutputWork) -> Result<(), String> {
        if self.pdf_include_source && self.request.as_ref().is_some_and(|request| request.snapshot.references_drawing()) {
            return Err("layout.export.pdf-source-owned-drawing".into());
        }
''')
replace(pdf, "PdfSection::Catalog|PdfSection::FormBegin|PdfSection::FormLength|", "PdfSection::Catalog|PdfSection::FormBegin|PdfSection::FormLength|PdfSection::SourceBegin|PdfSection::SourceLength|PdfSection::SourceSpec|")
replace(pdf, '                self.pdf_object(1, b"<< /Type /Catalog /Pages 2 0 R >>",work)?;', '''                if self.pdf_include_source {
                    let spec = self.pdf_source_id()? + 2;
                    self.pdf_object_format(1, format_args!("<< /Type /Catalog /Pages 2 0 R /Names << /EmbeddedFiles << /Names [({PDF_SOURCE_NAME}) {spec} 0 R] >> >> >>"), work)?;
                } else {
                    self.pdf_object(1, b"<< /Type /Catalog /Pages 2 0 R >>",work)?;
                }''')
replace(pdf, "if self.cards.forms.is_empty() { PdfSection::XrefBegin } else { PdfSection::FormBegin }", "if self.cards.forms.is_empty() { self.pdf_after_forms() } else { PdfSection::FormBegin }")
replace(pdf, "if self.pdf_cursor < self.cards.forms.len() { PdfSection::FormBegin } else { PdfSection::XrefBegin }", "if self.pdf_cursor < self.cards.forms.len() { PdfSection::FormBegin } else { self.pdf_after_forms() }")
replace(pdf, "            PdfSection::XrefBegin => {", '''            PdfSection::SourceBegin | PdfSection::SourceBytes | PdfSection::SourceEnd | PdfSection::SourceLength | PdfSection::SourceSpec => {
                self.encode_pdf_source_one(work)?;
            }
            PdfSection::XrefBegin => {''')
replace(pdf, "    /// 🫧️ Names the group form", '''    fn pdf_source_id(&self) -> Result<usize, String> {
        self.pdf_form_object_id(self.cards.forms.len())
    }

    fn pdf_after_forms(&self) -> PdfSection {
        if self.pdf_include_source { PdfSection::SourceBegin } else { PdfSection::XrefBegin }
    }

    fn encode_pdf_source_one(&mut self, work: &mut OutputWork) -> Result<(), String> {
        let id = self.pdf_source_id()?;
        match self.pdf_section {
            PdfSection::SourceBegin => {
                self.pdf_object_offset(id, work)?;
                self.output.append_format(format_args!("{id} 0 obj\\n<< /Type /EmbeddedFile /Subtype /application#2Fjson /Length {} 0 R >>\\nstream\\n", id + 1), work)?;
                self.pdf_content_start = self.output.len;
                self.package_json = Some(TypedJsonCursor::document());
                self.pdf_section = PdfSection::SourceBytes;
            }
            PdfSection::SourceBytes => {
                let snapshot = &self.request.as_ref().ok_or("layout-export-request-missing")?.snapshot;
                let (bytes, done) = self.package_json.as_mut().ok_or("layout-export-json-cursor")?.advance(snapshot)?;
                if self.output.len - self.pdf_content_start + bytes.len() > MAX_PDF_SOURCE_BYTES {
                    return Err("layout.export.pdf-source-size".into());
                }
                self.output.append(&bytes, work)?;
                if done {
                    self.package_json = None;
                    self.pdf_section = PdfSection::SourceEnd;
                }
            }
            PdfSection::SourceEnd => {
                self.pdf_xref_offset = self.output.len - self.pdf_content_start;
                self.output.append(b"\\nendstream\\nendobj\\n", work)?;
                self.pdf_section = PdfSection::SourceLength;
            }
            PdfSection::SourceLength => {
                let length = self.pdf_xref_offset;
                self.pdf_object_format(id + 1, format_args!("{length}"), work)?;
                self.pdf_section = PdfSection::SourceSpec;
            }
            PdfSection::SourceSpec => {
                self.pdf_object_format(id + 2, format_args!("<< /Type /Filespec /F ({PDF_SOURCE_NAME}) /UF ({PDF_SOURCE_NAME}) /EF << /F {id} 0 R /UF {id} 0 R >> >>"), work)?;
                self.pdf_section = PdfSection::XrefBegin;
            }
            _ => return Err("layout-export-pdf-source-state".into()),
        }
        Ok(())
    }

    /// 🫧️ Names the group form''')
s=pdf.read_text()
index=s.index("impl LayoutExportJob {")
pdf.write_text(s[:index]+'''const PDF_SOURCE_NAME: &str = "layout.layout.json";
const MAX_PDF_SOURCE_BYTES: usize = 2 * 1024 * 1024;

'''+s[index:])
import re
replace(editor / "🎮️commands/📕️export-pdf/🦀️.rs", "    pub pages: Option<String>,", "    pub pages: Option<String>,\n    pub include_source: Option<bool>,")
for path in editor.rglob("*.rs"):
    text = path.read_text()
    updated = re.sub(r"(\bExportPdf\s*\{\s*page_id:\s*None,\s*pages:\s*None)(\s*})", r"\1, include_source: None\2", text)
    if updated != text:
        path.write_text(updated)
replace(editor / "🧱️create-layout-app/🦀️.rs",
    '.command_args("exportPdf", export_page_args([ALL_PAGES, ACTIVE_PAGE]))',
    '''.command_args("exportPdf", export_page_args([ALL_PAGES, ACTIVE_PAGE]).into_iter().chain([
                ActionArgDef::toggle("includeSource", LocalizedLabel::native("Attach the complete editable Layout", "Vollständiges bearbeitbares Layout anhängen")).default_value(&false),
            ]))''')
replace(editor / "📤️export-tool-job/🧵️retained/🦀️.rs",
    ".with_original_images().with_pages(choice.pages).with_raster_scale(choice.scale)",
    ".with_original_images().with_pages(choice.pages).with_raster_scale(choice.scale).with_pdf_source(matches!(input.command, LayoutCommand::ExportPdf(payload) if payload.include_source == Some(true)))")
