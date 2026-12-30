/** 🧪️ Runs the actual Layout page header through independent XML and raster readers. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";
import sharp from "sharp";

const owner = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export";
const pages = readFileSync(join(owner, "📚️pages/🦀️.rs"), "utf8");
const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🗂️pages/svg-titles.json"), "utf8"));
const heading = pages.indexOf("    pub(super) fn open_page");
const next = pages.indexOf("    /// ✅️ Ends", heading);
assert.ok(heading >= 0 && next > heading);
const header = pages.slice(heading, next).replaceAll("pub(super) ", "");
const path = resolve(owner, "📚️pages/🏷️svg-title/🦀️.rs");
const include = existsSync(path) ? "#[path = " + JSON.stringify(path) + "] mod svg_title;" : "";
const payload = value => JSON.stringify(value).replace(/\\u([0-9a-f]{4})/gi, "\\u{$1}");
const inputs = fixture.map(row => "(" + payload(row.page.repeat(row.repeat ?? 1)) + "," + payload(row.document) + ")").join(",");
const dir = mkdtempSync(join(fileURLToPath(new URL("./🗑️generated/", import.meta.url)), "svg-titles-"));
try {
  const input = join(dir, "writer.rs");
  const bin = join(dir, process.platform === "win32" ? "writer.exe" : "writer");
  const rust = [
    include,
    "use std::fmt::Arguments;",
    "struct Output(Vec<u8>); struct OutputWork;",
    "impl Output { fn append(&mut self, data: &[u8], _: &mut OutputWork) -> Result<(), String> { assert!(data.len() <= 256); self.0.extend_from_slice(data); Ok(()) } fn append_format(&mut self, text: Arguments<'_>, w: &mut OutputWork) -> Result<(), String> { self.append(text.to_string().as_bytes(), w) } }",
    "enum LayoutExportKind { Png, Svg, Other } enum PngRowSection { Initialize }",
    "struct Fidelity { svg_phase: usize, svg_segment: usize, svg_byte: usize } impl Fidelity { fn reset_sample(&mut self) {} }",
    "struct Page { width: f64, height: f64, name: String }",
    "struct Snapshot { name: String } struct Request { kind: LayoutExportKind, snapshot: Snapshot }",
    "struct Job { request: Option<Request>, fidelity: Option<Fidelity>, encode_cursor: usize, output: Output, png_row_section: PngRowSection, png_shape_cursor: usize, png_fill_x: usize, page: Page, svg_title_byte: Option<usize> }",
    "fn finite_dimension(value: f64) -> Result<f64, String> { Ok(value) }",
    "impl Job {",
    "fn page_items(&self) -> (usize,usize) { (0,0) }",
    "fn page(&self) -> Result<&Page, String> { Ok(&self.page) }",
    "fn begin_png(&mut self) -> Result<(), String> { unreachable!() }",
    header,
    "}",
    "fn main() {",
    " let rows = [" + inputs + "]; let args: Vec<_> = std::env::args().skip(1).collect();",
    " let i: usize = args[0].parse().unwrap(); let (name, document) = rows[i];",
    " let mut job = Job { request: Some(Request { kind: LayoutExportKind::Svg, snapshot: Snapshot { name: document.into() } }), fidelity: None, encode_cursor: 0, output: Output(vec![]), png_row_section: PngRowSection::Initialize, png_shape_cursor: 0, png_fill_x: 0, page: Page { width: 120., height: 80., name: name.into() }, svg_title_byte: None };",
    " let work = &mut OutputWork; job.open_page(work).unwrap();",
    pages.includes("fn encode_svg_title(") ? " while job.encode_svg_title(work).unwrap() {}" : "",
    ' job.output.append(br#"<rect width="20" height="20" fill="blue"/></svg>"#, work).unwrap();',
    " std::fs::write(&args[1], &job.output.0).unwrap();",
    "}",
  ].join("\n");
  writeFileSync(input, rust);
  execFileSync("rustc", ["--edition=2021", "-A", "dead_code", input, "-o", bin], { stdio: "inherit" });
  for (const [index, row] of fixture.entries()) {
    const file = join(dir, index + ".svg");
    execFileSync(bin, [String(index), file]);
    const data = readFileSync(file, "utf8");
    const dom = new JSDOM(data, { contentType: "image/svg+xml" });
    try {
      const root = dom.window.document.documentElement;
      const title = root.querySelector("title");
      assert.equal(title?.textContent ?? null, row.title?.repeat(row.repeat ?? 1) ?? null, "page " + index);
      assert.equal(root.firstElementChild?.localName, title ? "title" : "rect");
      assert.equal(root.querySelector("[id=fake]"), null);
      assert.equal(root.getAttribute("width"), "120pt");
      assert.equal(root.getAttribute("height"), "80pt");
    } finally { dom.window.close(); }
    const { data: pixels, info } = await sharp(Buffer.from(data)).removeAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.equal(info.width, 120);
    assert.equal(info.height, 80);
    const pixel = (x, y) => [...pixels.subarray((y * info.width + x) * 3, (y * info.width + x) * 3 + 3)];
    assert.deepEqual(pixel(4, 4), [0, 0, 255]);
    assert.deepEqual(pixel(40, 40), [255, 255, 255]);
  }
  console.log(JSON.stringify({ cases: fixture.length, readers: ["JSDOM", "Sharp"] }));
} finally { rmSync(dir, { recursive: true, force: true }); }
