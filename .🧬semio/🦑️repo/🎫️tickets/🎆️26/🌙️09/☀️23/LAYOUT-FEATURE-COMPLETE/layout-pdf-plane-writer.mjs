/** 📕️ Exercises the live native PDF Unicode object states with real embedded fonts and readers. */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export";
const pdf = join(owner, "📕️pdf-png-and-package-encoding");
const source = readFileSync(join(pdf, "🦀️.rs"), "utf8");
const contracts = readFileSync(join(owner, "📜️export-contract-and-state/🦀️.rs"), "utf8");
const exact = (text, first, last) => {
  const start = text.indexOf(first);
  const end = text.indexOf(last, start);
  assert.ok(start >= 0 && end > start, first);
  return text.slice(start, end);
};
const enumCode = exact(contracts, "pub(super) enum PdfSection {", "\n}");
const ids = exact(source, "    fn pdf_form_object_id", "    /// 🫧️ Names");
const type0 = exact(source, "            PdfSection::FontType0 =>", "            PdfSection::FontDescriptor =>");
const states = exact(source, "            PdfSection::UnicodeBegin =>", "            PdfSection::FormBegin =>");
const documentInfo = exact(source, "            PdfSection::DocumentInfo =>", "            PdfSection::XrefBegin =>");
const xref = exact(source, "            PdfSection::XrefBegin =>", "            PdfSection::Complete =>");
const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(root, { recursive: true });
const staging = mkdtempSync(join(root, "pdf-unicode-writer-"));
try {
  const r = join(staging, "witness.rs");
  const bin = join(staging, process.platform === "win32" ? "witness.exe" : "witness");
  const font = resolve("🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf");
  const unicode = resolve(pdf, "🔤️unicode/🦀️.rs");
  writeFileSync(r, `
  #[path = ${JSON.stringify(unicode)}] mod unicode;
  #[path = ${JSON.stringify(resolve(pdf, "🏷️page-labels/🦀️.rs"))}] mod page_labels;
  use std::fmt::Arguments;
  ${enumCode}
  }
  struct Font { postscript_name: &'static str }
  static LAYOUT_SANS_FACE: Font = Font { postscript_name: "MapLabelSans" };
  struct Output { bytes: Vec<u8>, len: usize }
  struct OutputWork;
  impl Output {
    fn append(&mut self, data: &[u8], _: &mut OutputWork) -> Result<(), String> {
      self.bytes.extend_from_slice(data); self.len += data.len(); Ok(())
    }
    fn append_format(&mut self, text: Arguments<'_>, w: &mut OutputWork) -> Result<(), String> {
      self.append(text.to_string().as_bytes(), w)
    }
  }
  struct Fidelity { images: usize }
  impl Fidelity { fn image_count(&self) -> usize { self.images } }
  struct Cards { forms: Vec<()> }
  struct NamedSnapshot { name: String }
  struct Request { snapshot: NamedSnapshot }
  struct Writer {
    request: Option<Request>, fidelity: Option<Fidelity>, pdf_pages: Vec<()>, cards: Cards, pdf_section: PdfSection,
    pdf_unicode_plane: usize, pdf_unicode_usage: unicode::PlaneUsage,
    pdf_primitive_cursor: usize, pdf_cursor: usize, pdf_content_start: usize, pdf_xref_offset: usize,
    pdf_offsets: Vec<u32>, output: Output,
  }
  impl Writer {
    ${ids}
    fn pdf_object_offset(&mut self, id: usize, _: &mut OutputWork) -> Result<(), String> {
      assert_eq!(self.pdf_offsets.len() + 1, id);
      self.pdf_offsets.push(self.output.len as u32); Ok(())
    }
    fn pdf_object_format(&mut self, id: usize, body: Arguments<'_>, w: &mut OutputWork) -> Result<(), String> {
      self.pdf_object_offset(id, w)?;
      self.output.append_format(format_args!("{id} 0 obj\\n{body}\\nendobj\\n"), w)
    }
    fn step(&mut self, work: &mut OutputWork) -> Result<(), String> {
      let page_count = self.pdf_pages.len();
      match self.pdf_section {
        ${type0}
        ${states}
        ${documentInfo}
        ${xref}
        _ => return Err("unavailable witness state".into()),
      }
      Ok(())
    }
  }
  fn main() {
    let a: Vec<_> = std::env::args().skip(1).collect();
    let mut out = Writer {
      request: Some(Request { snapshot: NamedSnapshot { name: a[2].clone() } }),
      fidelity: Some(Fidelity { images: 0 }), pdf_pages: vec![()], cards: Cards { forms: vec![] },
      pdf_section: PdfSection::FontType0, pdf_unicode_plane: 0, pdf_unicode_usage: Default::default(),
      pdf_cursor: 0, pdf_primitive_cursor: 0, pdf_content_start: 0, pdf_xref_offset: 0, pdf_offsets: vec![],
      output: Output { bytes: vec![], len: 0 },
    };
    let w = &mut OutputWork;
    let font = std::fs::read(${JSON.stringify(font)}).unwrap();
    out.output.append(b"%PDF-1.7\\n", w).unwrap();
    out.pdf_object_format(1, format_args!("<< /Type /Catalog /Pages 2 0 R >>"), w).unwrap();
    out.pdf_object_format(2, format_args!("<< /Type /Pages /Kids [7 0 R] /Count 1 >>"), w).unwrap();
    out.step(w).unwrap();
    out.step(w).unwrap();
    out.pdf_object_format(5, format_args!("<< /Type /FontDescriptor /FontName /MapLabelSans /Flags 32 /FontBBox [-1400 -500 3200 1900] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 750 /StemV 80 /FontFile2 6 0 R >>"), w).unwrap();
    out.pdf_object_offset(6, w).unwrap();
    out.output.append_format(format_args!("6 0 obj\\n<< /Length {} /Length1 {} >>\\nstream\\n", font.len(), font.len()), w).unwrap();
    out.output.append(&font, w).unwrap();
    out.output.append(b"\\nendstream\\nendobj\\n", w).unwrap();
    let fonts = out.pdf_font_resources_id().unwrap();
    out.pdf_object_format(7, format_args!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 800 200] /Resources << /Font {fonts} 0 R >> /Contents 8 0 R >>"), w).unwrap();
    let mut contents = String::new();
    use std::fmt::Write as _;
    let mut plane = None;
    contents.push_str("BT 3 Tr 20 100 Td ");
    for scalar in a[0].chars() {
      let (next, code) = out.pdf_unicode_usage.record(scalar);
      if plane != Some(next) {
        if plane.is_some() { contents.push_str("> Tj "); }
        write!(contents, "/F{} 14 Tf <", next + 1).unwrap();
        plane = Some(next);
      }
      write!(contents, "{code:04X}").unwrap();
    }
    if plane.is_some() { contents.push_str("> Tj "); }
    contents.push_str("ET\\n");
    out.pdf_object_format(8, format_args!("<< /Length 9 0 R >>\\nstream\\n{contents}\\nendstream"), w).unwrap();
    out.pdf_object_format(9, format_args!("{}", contents.len()), w).unwrap();
    out.pdf_section = PdfSection::UnicodeBegin;
    for _ in 0..3000 {
      if out.pdf_section == PdfSection::Complete { break; }
      out.step(w).unwrap();
    }
    assert_eq!(out.pdf_section, PdfSection::Complete);
    std::fs::write(&a[1], out.output.bytes).unwrap();
  }`.replace("pub(super) enum PdfSection", "#[derive(PartialEq, Debug)] enum PdfSection"));
  execFileSync("rustc", ["--edition=2021", "-A", "dead_code", r, "-o", bin], { stdio: "inherit" });
  const vectors = JSON.parse(readFileSync(fileURLToPath(new URL("./layout-pdf-title-vectors.json", import.meta.url)), "utf8"));
  for (const [index, { text: expected, title: titleStem, copies }] of vectors.entries()) {
    const title = titleStem.repeat(copies);
    const file = join(staging, index + ".pdf");
    execFileSync(bin, [expected, file, title], { stdio: "inherit" });
    const data = readFileSync(file);
    const contents = data.toString("latin1");
    assert.equal((contents.match(/\/Encoding \/Identity-H/g) ?? []).length, new Set([0, ...Array.from(expected, scalar => scalar.codePointAt(0) >>> 16)]).size);
    const doc = await getDocument({ data: new Uint8Array(data), disableFontFace: true, useSystemFonts: false }).promise;
    try {
      const page = await doc.getPage(1);
      const copied = (await page.getTextContent({ disableNormalization: true })).items.map(row => row.str ?? "").join("");
      assert.deepEqual(page.view, [0, 0, 800, 200]);
      assert.equal(copied, expected);
      assert.equal((await doc.getMetadata()).info.Title ?? "", title);
    } finally { await doc.destroy(); }
    if (process.platform === "darwin") {
      const readText = 'ObjC.import("PDFKit"); function run(argv) { return ObjC.unwrap($.PDFDocument.alloc.initWithURL($.NSURL.fileURLWithPath(argv[0])).string); }';
      const native = spawnSync("osascript", ["-l", "JavaScript", "-e", readText, file], { encoding: "utf8" });
      assert.equal(native.status, 0, native.stderr);
      assert.equal(native.stdout.trim(), expected);
    }
  }
  console.log(`Read ${vectors.length} PDFs from the live Rust font and Unicode object state code`);
} finally { rmSync(staging, { recursive: true, force: true }); }
