"""Compile Layout's actual PDF attachment emission with a small isolated writer."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
layout = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any")
encoder = (layout / "✏️editor/⚙️engine/📤️export/📕️pdf-png-and-package-encoding/🦀️.rs").read_text()
io = (layout / "🚪️io/🔀️interchange/🦀️.rs").read_text()
constants = "\n".join(line for line in io.splitlines() if line.startswith(("pub const PDF_EDITABLE_SOURCE_NAME", "pub const MAX_PDF_EDITABLE_SOURCE_BYTES")))
catalog = encoder.split("            PdfSection::Catalog => {", 1)[1].split("            PdfSection::Pages => {", 1)[0].rsplit("}", 1)[0]
methods = encoder[encoder.index("    fn pdf_source_id"):encoder.index("    /// 🫧️ Names the group form")]
source = r'''
use std::{fmt, fs};

const LAYOUT_EXPORT_PDF_SOURCE_LIMIT: &str = "layout.export.pdf-source-size";

#[derive(Clone, Copy, PartialEq, Eq)]
enum PdfSection { Catalog, Pages, SourceBegin, SourceBytes, SourceEnd, SourceLength, SourceSpec, XrefBegin }

#[derive(Default)]
struct Output { bytes: Vec<u8>, len: usize }
struct OutputWork;

impl Output {
    fn append(&mut self, data: &[u8], _: &mut OutputWork) -> Result<(), String> {
        self.bytes.extend_from_slice(data);
        self.len += data.len();
        Ok(())
    }
    fn append_format(&mut self, data: fmt::Arguments<'_>, work: &mut OutputWork) -> Result<(), String> {
        self.append(data.to_string().as_bytes(), work)
    }
}

struct TypedJsonCursor { offset: usize }
impl TypedJsonCursor {
    fn document() -> Self { Self { offset: 0 } }
    fn advance(&mut self, snapshot: &[u8]) -> Result<(Vec<u8>, bool), String> {
        let next = snapshot.len().min(self.offset + 601);
        let chunk = snapshot[self.offset..next].to_vec();
        self.offset = next;
        Ok((chunk, next == snapshot.len()))
    }
}

struct Request { snapshot: Vec<u8> }
#[derive(Default)]
struct Cards { forms: Vec<()> }

struct Export {
    output: Output,
    offsets: Vec<usize>,
    pdf_include_source: bool,
    pdf_section: PdfSection,
    pdf_content_start: usize,
    pdf_xref_offset: usize,
    package_json: Option<TypedJsonCursor>,
    request: Option<Request>,
    cards: Cards,
}

impl Export {
    fn pdf_form_object_id(&self, form: usize) -> Result<usize, String> { Ok(5 + 2 * form) }
    fn pdf_object_offset(&mut self, id: usize, _: &mut OutputWork) -> Result<(), String> {
        if id != self.offsets.len() + 1 { return Err("invalid offset order".into()); }
        self.offsets.push(self.output.len);
        Ok(())
    }
    fn pdf_object(&mut self, id: usize, data: &[u8], work: &mut OutputWork) -> Result<(), String> {
        self.pdf_object_offset(id, work)?;
        self.output.append_format(format_args!("{id} 0 obj\n"), work)?;
        self.output.append(data, work)?;
        self.output.append(b"\nendobj\n", work)
    }
    fn pdf_object_format(&mut self, id: usize, data: fmt::Arguments<'_>, work: &mut OutputWork) -> Result<(), String> {
        self.pdf_object(id, data.to_string().as_bytes(), work)
    }
    fn catalog(&mut self, work: &mut OutputWork) -> Result<(), String> {
        CATALOG
        Ok(())
    }
    METHODS
}

fn fixture(snapshot: Vec<u8>, include: bool) -> Result<Vec<u8>, String> {
    let mut export = Export {
        output: Output::default(), offsets: vec![], pdf_include_source: include,
        pdf_section: PdfSection::Catalog, pdf_content_start: 0, pdf_xref_offset: 0,
        package_json: None, request: Some(Request { snapshot }), cards: Cards::default(),
    };
    let work = &mut OutputWork;
    export.output.append(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n", work)?;
    export.catalog(work)?;
    export.pdf_object(2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", work)?;
    export.pdf_object(3, b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R >>", work)?;
    export.pdf_object(4, b"<< /Length 0 >>\nstream\n\nendstream", work)?;
    export.pdf_section = export.pdf_after_forms();
    while export.pdf_section != PdfSection::XrefBegin { export.encode_pdf_source_one(work)?; }
    let start = export.output.len;
    let size = export.offsets.len() + 1;
    export.output.append_format(format_args!("xref\n0 {size}\n0000000000 65535 f \n"), work)?;
    for offset in export.offsets { export.output.append_format(format_args!("{offset:010} 00000 n \n"), work)?; }
    export.output.append_format(format_args!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n"), work)?;
    Ok(export.output.bytes)
}

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let snapshot = fs::read(&args[1]).unwrap();
    fs::write(&args[2], fixture(snapshot.clone(), true).unwrap()).unwrap();
    fs::write(&args[3], fixture(snapshot, false).unwrap()).unwrap();
    assert_eq!(fixture(vec![b'x'; MAX_PDF_EDITABLE_SOURCE_BYTES + 1], true).unwrap_err(), LAYOUT_EXPORT_PDF_SOURCE_LIMIT);
}
'''
harness = generated / "layout-pdf-wire.rs"
binary = generated / "layout-pdf-wire"
harness.write_text(constants + "\n" + source.replace("CATALOG", catalog).replace("METHODS", methods))
subprocess.run([sys.argv[1], "--edition", "2021", str(harness), "-o", str(binary)], check=True)
subprocess.run([str(binary), str(generated / "layout-en.json"), str(generated / "layout-source-wire.pdf"), str(generated / "layout-no-source-wire.pdf")], check=True)
