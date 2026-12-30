/** 📰️ Renders the real Rust crop-mark geometry with PDF.js and checks an independent canvas reference. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createCanvas } from "@napi-rs/canvas";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import { pdfPageWitness } from "./layout-pdf-page-witness.mjs";

const editor = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const exportRoot = join(editor, "⚙️engine/📤️export");
const fixture = JSON.parse(await readFile(join(exportRoot, "🧪️tests/🗂️pages/crop-marks.json")));
const geometry = resolve(exportRoot, "🎯️options/📕️pdf-bleed/🦀️.rs");
const validator = await readFile(join(exportRoot, "✅️validate-plan-and-svg/🦀️.rs"), "utf8");
const dimension = validator.match(/fn finite_dimension\(value:[^]*?\n\}/u)?.[0];
assert.ok(dimension);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const root = await mkdtemp(join(generated, "crop-"));
const bin = join(root, process.platform === "win32" ? "marks.exe" : "marks");
const source = join(root, "marks.rs");
const { createCanvas: pdfCanvas } = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas");

try {
  await writeFile(source, `extern crate self as semio_plugin;
#[derive(Debug)] pub struct Fault;
pub enum FaultOrigin { App }
pub struct FaultCode;
impl FaultCode { pub fn new(_: &str) -> Self { Self } }
impl Fault { pub fn new(_: FaultOrigin, _: FaultCode, _: &str) -> Self { Self } }
${dimension}
#[path = ${JSON.stringify(geometry.replaceAll("\\", "/"))}] mod geometry;
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let points = args[0].parse().unwrap();
    let width = args[2].parse().unwrap();
    let height = args[3].parse().unwrap();
    let option = geometry::PdfBleed::from_points(points).unwrap().with_crop_marks(args[1] == "true");
    let geometry = option.page(width, height).unwrap();
    println!("/MediaBox {} /TrimBox {} /BleedBox {}", geometry.media(), geometry.trim, geometry.bleed());
    if let Some(marks) = geometry.crop_marks() { print!("{marks}"); }
}
`);
  const compiler = process.env.SEMIO_LAYOUT_NATIVE_COMPILER ?? "rustc";
  execFileSync("repo", ["capacity", "run", "--memory=384", "--cpu=1", "--",
    compiler, "--edition=2021", "-A", "dead_code", source, "-o", bin], { stdio: "inherit" });
  for (const { input, media, trim, bleed, segments } of fixture.cases) {
    const raw = execFileSync(bin, [String(input.bleedPoints ?? 0), String(input.cropMarks === true), String(fixture.width), String(fixture.height)], { encoding: "utf8" });
    const end = raw.indexOf("\n");
    const dict = raw.slice(0, end);
    const marks = raw.slice(end + 1);
    assert.equal(dict, `/MediaBox [${media.join(" ")}] /TrimBox [${trim.join(" ")}] /BleedBox [${bleed.join(" ")}]`);
    const lines = [...marks.matchAll(/^([\d.]+) ([\d.]+) m ([\d.]+) ([\d.]+) l$/gmu)].map(row => row.slice(1).map(Number));
    assert.deepEqual(lines, segments);
    const loading = getDocument({ data: new Uint8Array(pdfPageWitness(dict, marks)), stopAtErrors: true });
    try {
      const pdf = await loading.promise;
      const first = await pdf.getPage(1);
      assert.deepEqual(first.view, media);
      const scale = 8;
      const viewport = first.getViewport({ scale });
      const actual = pdfCanvas(viewport.width, viewport.height).getContext("2d");
      await first.render({ canvasContext: actual, viewport, background: "rgb(255,255,255)" }).promise;
      const expected = createCanvas(viewport.width, viewport.height).getContext("2d");
      expected.fillStyle = "white";
      expected.fillRect(0, 0, viewport.width, viewport.height);
      expected.scale(scale, scale);
      expected.strokeStyle = "black";
      expected.lineWidth = 0.25;
      expected.beginPath();
      for (const [x, y, endX, endY] of segments) {
        expected.moveTo(x, media[3] - y);
        expected.lineTo(endX, media[3] - endY);
      }
      expected.stroke();
      const read = (ctx, x, y) => ctx.getImageData(x * scale, (media[3] - y) * scale, 1, 1).data[0];
      for (const [x, y, endX, endY] of segments) {
        const midX = (x + endX) / 2;
        const midY = (y + endY) / 2;
        assert.ok(read(actual, midX, midY) < 70 && read(expected, midX, midY) < 70);
      }
      assert.equal(read(actual, (bleed[0] + bleed[2]) / 2, (bleed[1] + bleed[3]) / 2), 255);
    } finally {
      await loading.destroy();
    }
  }
  console.log("PDF.js checked the four media, trim and bleed cases and 16 crop marks against the canvas reference.");
} finally {
  await rm(root, { recursive: true, force: true });
}
