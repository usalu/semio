/** 📕️ Reads the actual native catalog and page-tree states through independent PDF readers. */
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import sharp from "sharp";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export";
const pdf = join(owner, "📕️pdf-png-and-package-encoding");
const source = readFileSync(join(pdf, "🦀️.rs"), "utf8");
const contracts = readFileSync(join(owner, "📜️export-contract-and-state/🦀️.rs"), "utf8");
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🗂️pages/labels.json"), "utf8"));
const exact = (text, first, last) => {
  const start = text.indexOf(first);
  const end = text.indexOf(last, start);
  assert.ok(start >= 0 && end > start, first);
  return text.slice(start, end);
};
const header = exact(source, "    pub(super) fn begin_pdf(", "    pub(super) fn raster_read_depth(").match(/append\(b"([^"]+)"/u)?.[1];
assert.ok(header, "The production PDF header");
const enumCode = exact(contracts, "pub(super) enum PdfSection {", "\n}").replace("pub(super)", "");
const labels = resolve(pdf, "🏷️page-labels/🦀️.rs");
const include = existsSync(labels) ? "#[path = " + JSON.stringify(labels) + "] mod page_labels;" : "";
const rustFixture = fixture.pages.map(({ name, repeat = 1, points: [width, height] }) =>
  'Page { name: r###"' + name.repeat(repeat) + '"###, width: ' + width + ', height: ' + height + ' }').join(",\n");
const dir = mkdtempSync(join(fileURLToPath(new URL("./🗑️generated/", import.meta.url)), "pdf-labels-"));
try {
  const rs = join(dir, "writer.rs");
  const bin = join(dir, process.platform === "win32" ? "writer.exe" : "writer");
  const template = [
    include,
    "#[derive(Clone, Copy, PartialEq)] " + enumCode + "}",
    "use std::fmt::Arguments;",
    "struct Page { name: &'static str, width: usize, height: usize }",
    "struct Snapshot { pages: Vec<Page>, name: String }",
    "struct Request { snapshot: Snapshot }",
    "#[derive(Clone, Copy)] struct Selection<'a>(&'a [usize]);",
    "impl Selection<'_> { fn nth(self, n: usize) -> Option<usize> { self.0.get(n).copied() } }",
    "struct OutputWork;",
    "struct Output { bytes: Vec<u8>, len: usize }",
    "impl Output {",
    " fn append(&mut self, data: &[u8], _: &mut OutputWork) -> Result<(), String> { assert!(data.len() <= 256); self.bytes.extend_from_slice(data); self.len += data.len(); Ok(()) }",
    " fn append_format(&mut self, text: Arguments<'_>, w: &mut OutputWork) -> Result<(), String> { self.append(text.to_string().as_bytes(), w) }",
    "}",
    "struct Writer { request: Option<Request>, chosen: Vec<usize>, output: Output, pdf_cursor: usize, pdf_primitive_cursor: usize, pdf_section: PdfSection, pdf_offsets: Vec<u32>, pdf_xref_offset: usize }",
    "impl Writer {",
    " fn selection(&self) -> Selection<'_> { Selection(&self.chosen) }",
    exact(source, "    fn pdf_page_object_id(", "    fn pdf_form_object_id("),
    " fn pdf_object_offset(&mut self, id: usize, _: &mut OutputWork) -> Result<(), String> { assert_eq!(self.pdf_offsets.len() + 1, id); self.pdf_offsets.push(self.output.len as u32); Ok(()) }",
    " fn pdf_object(&mut self, id: usize, body: &[u8], w: &mut OutputWork) -> Result<(), String> { self.pdf_object_offset(id, w)?; self.output.append_format(format_args!(\"{id} 0 obj\\n\"), w)?; self.output.append(body, w)?; self.output.append(b\"\\nendobj\\n\", w) }",
    " fn step(&mut self, work: &mut OutputWork) -> Result<(), String> { let page_count = self.chosen.len(); match self.pdf_section {",
    exact(source, "            PdfSection::Catalog =>", "            PdfSection::FontType0 =>"),
    exact(source, source.includes("            PdfSection::DocumentInfo =>") ? "            PdfSection::DocumentInfo =>" : "            PdfSection::XrefBegin =>", "            PdfSection::Complete =>"),
    " _ => panic!(\"unexpected catalog state\"), } Ok(()) }",
    "}",
    "fn main() {",
    " let a: Vec<_> = std::env::args().skip(1).collect();",
    " let chosen: Vec<usize> = a[1].split(',').map(|s| s.parse().unwrap()).collect();",
    " let mut writer = Writer { request: Some(Request { snapshot: Snapshot { pages: vec![" + rustFixture + "], name: a[2].clone() } }), chosen: chosen.clone(), pdf_section: PdfSection::Catalog, output: Output { bytes: vec![], len: 0 }, pdf_cursor: 0, pdf_primitive_cursor: 0, pdf_offsets: vec![], pdf_xref_offset: 0 };",
    ' let w = &mut OutputWork; writer.output.append(b"' + header + '", w).unwrap();',
    " for _ in 0..100 { if writer.pdf_section == PdfSection::FontType0 { break; } writer.step(w).unwrap(); }",
    " assert!(writer.pdf_section == PdfSection::FontType0);",
    " for id in 3..7 { writer.pdf_object(id, b\"null\", w).unwrap(); }",
    " for (ordinal, source) in chosen.into_iter().enumerate() {",
    "  let page = &writer.request.as_ref().unwrap().snapshot.pages[source];",
    "  let (width, height) = (page.width, page.height); let id = Writer::pdf_page_object_id(ordinal);",
    "  writer.pdf_object(id, format!(\"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << >> /Contents {} 0 R >>\", id + 1).as_bytes(), w).unwrap();",
    "  let paint = b\"0 0 1 rg 0 0 16 16 re f\\n\";",
    "  writer.pdf_object(id + 1, format!(\"<< /Length {} >>\\nstream\\n{}endstream\", paint.len(), std::str::from_utf8(paint).unwrap()).as_bytes(), w).unwrap();",
    "  writer.pdf_object(id + 2, b\"null\", w).unwrap();",
    " }",
    source.includes("            PdfSection::DocumentInfo =>") ? " writer.pdf_section = if a[2].is_empty() { PdfSection::XrefBegin } else { PdfSection::DocumentInfo };" : " writer.pdf_section = PdfSection::XrefBegin;",
    " for _ in 0..100 { if writer.pdf_section == PdfSection::Complete { break; } writer.step(w).unwrap(); }",
    " assert!(writer.pdf_section == PdfSection::Complete); std::fs::write(&a[0], writer.output.bytes).unwrap();",
    "}",
  ].join("\n");
  writeFileSync(rs, template);
  execFileSync("rustc", ["--edition=2021", "-A", "dead_code", rs, "-o", bin], { stdio: "inherit" });
  for (const [index, { selected, title, titleRepeat = 1 }] of fixture.cases.entries()) {
    const file = join(dir, index + ".pdf");
    const expectedTitle = title.repeat(titleRepeat);
    execFileSync(bin, [file, selected.join(","), expectedTitle]);
    const pages = selected.map(source => fixture.pages[source]);
    const expected = pages.map(({ name, repeat = 1 }, at) => name.repeat(repeat) || String(selected[at] + 1));
    const document = await getDocument({ data: new Uint8Array(readFileSync(file)) }).promise;
    try {
      assert.deepEqual(await document.getPageLabels(), expected);
      assert.equal((await document.getMetadata()).info.Title, expectedTitle || undefined);
      assert.equal((await document.getMetadata()).info.PDFFormatVersion, fixture.pdfVersion);
      assert.equal((await document.getViewerPreferences())?.PrintScaling, fixture.printScaling);
      for (const [index, { points }] of pages.entries()) {
        const page = await document.getPage(index + 1);
        assert.deepEqual(page.view, [0, 0, ...points]);
      }
    } finally { await document.destroy(); }
    if (process.platform === "darwin") {
      const readLabels = 'ObjC.import("PDFKit"); function run(argv) { const d = $.PDFDocument.alloc.initWithURL($.NSURL.fileURLWithPath(argv[0])); const attrs = ObjC.deepUnwrap(d.documentAttributes) || {}; return JSON.stringify({title: attrs.Title || null, labels: Array.from({length: Number(d.pageCount)}, (_, index) => ObjC.unwrap(d.pageAtIndex(index).label))}); }';
      const native = spawnSync("osascript", ["-l", "JavaScript", "-e", readLabels, file], { encoding: "utf8" });
      assert.equal(native.status, 0, native.stderr);
      assert.deepEqual(JSON.parse(native.stdout), { title: expectedTitle || null, labels: expected });
    }
    if (process.env.SEMIO_PDF_LABELS_RENDER === "1") {
      const render = join(dir, "page-" + index);
      execFileSync("pdftoppm", ["-r", "72", "-png", file, render], { stdio: "inherit" });
      for (const [ordinal, { points }] of pages.entries()) {
        const { data, info } = await sharp(render + "-" + (ordinal + 1) + ".png").removeAlpha().raw().toBuffer({ resolveWithObject: true });
        assert.deepEqual([info.width, info.height], points);
        const pixel = (x, y) => [...data.subarray((y * info.width + x) * 3, (y * info.width + x) * 3 + 3)];
        assert.deepEqual(pixel(4, info.height - 4), [0, 0, 255]);
        assert.deepEqual(pixel(19, info.height - 4), [255, 255, 255]);
      }
    }
  }
  console.log(JSON.stringify({ cases: fixture.cases.length, readers: process.platform === "darwin" ? ["PDF.js", "PDFKit"] : ["PDF.js"] }));
} finally { rmSync(dir, { recursive: true, force: true }); }
