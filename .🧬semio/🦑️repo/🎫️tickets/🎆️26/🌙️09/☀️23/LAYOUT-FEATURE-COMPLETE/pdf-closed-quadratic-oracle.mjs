/** 🖋️ Renders the actual PDF path segment arm against the same path in an independent SVG reader. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";
import sharp from "sharp";
import fixture from "./pdf-closed-quadratic.json" with { type: "json" };

const { createCanvas } = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas");
const source = execFileSync("rg", ["-l", "pdf_path_first", "✏️s/🔌️plugins/📏️layout", "-g", "*.rs"], { encoding: "utf8" }).split("\n").find(path => path.endsWith("📕️pdf-png-and-package-encoding/🦀️.rs"));
const code = readFileSync(source, "utf8");
const opening = code.indexOf("match segment {", code.indexOf("if let Some(segment) = path.segments.get(self.pdf_primitive_cursor"));
const lastArm = code.indexOf('_=>return Err("layout-export-path-arc-unresolved".into()),', opening);
assert.ok(opening >= 0 && lastArm > opening);
const good = code.slice(opening, code.indexOf("}", lastArm) + 1);
const old = good.replace("self.pdf_path_current=self.pdf_path_first;", "");
assert.notEqual(old, good);
const broken = process.argv[2] === "--without-restore";
const scratch = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(scratch, { recursive: true });
const rust = join(scratch, "quad-probe.rs");
const binary = join(scratch, process.platform === "win32" ? "quad-probe.exe" : "quad-probe");
const controls = fixture.segments.map(([command, ...v]) => {
  const pair = i => `[${Array.from({ length: 2 }, (_, index) => Number(v[i + index]).toFixed(1)).join(",")}]`;
  switch (command) {
    case "M": return `PathSegment::Move{to:${pair(0)}}`;
    case "L": return `PathSegment::Line{to:${pair(0)}}`;
    case "Q": return `PathSegment::Quad{ctrl:${pair(0)},to:${pair(2)}}`;
    case "C": return `PathSegment::Cubic{ctrl1:${pair(0)},ctrl2:${pair(2)},to:${pair(4)}}`;
    case "Z": return "PathSegment::Close";
  }
  assert.fail(command);
});
writeFileSync(rust, `
use std::fmt::Write;
enum PathSegment {
    Move{to:[f64;2]}, Line{to:[f64;2]}, Quad{ctrl:[f64;2],to:[f64;2]},
    Cubic{ctrl1:[f64;2],ctrl2:[f64;2],to:[f64;2]}, Close, Arc
}
#[derive(Default)] struct Out(String);
impl Out {
    fn append_format(&mut self, data:std::fmt::Arguments<'_>, _: &mut ()) -> Result<(),String> {
        self.0.write_fmt(data).map_err(|e| e.to_string())
    }
    fn append(&mut self, data: &[u8], _: &mut ()) -> Result<(),String> {
        self.0.push_str(std::str::from_utf8(data).map_err(|e| e.to_string())?); Ok(())
    }
}
#[derive(Default)] struct W { output: Out, pdf_path_current:[f64;2], pdf_path_first:[f64;2] }
impl W {
    fn write(&mut self, segment:&PathSegment, work:&mut ()) -> Result<(),String> {
        ${broken ? old : good}
        Ok(())
    }
}
fn main() {
    let mut writer=W::default();
    for segment in [${controls.join(",")}] { writer.write(&segment,&mut ()).unwrap(); }
    print!("{}",writer.output.0);
}
`);
execFileSync("rustc", ["--edition=2021", "-Awarnings", rust, "-o", binary]);
const rendered = execFileSync(binary, [], { encoding: "utf8" });
const hud = fixture.width + " " + fixture.height;
const stream = `1 0 0 -1 0 ${fixture.height} cm\n0 0 0 RG ${fixture.stroke} w 1 J 1 j\n${rendered}S\n`;
const objects = [
  "<< /Type /Catalog /Pages 2 0 R >>",
  "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
  `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${hud}] /Resources << >> /Contents 4 0 R >>`,
  `<< /Length ${Buffer.byteLength(stream)} >>\nstream\n${stream}endstream`,
];
let body = "%PDF-1.4\n";
const offsets = [];
for (const [index, object] of objects.entries()) {
  offsets.push(Buffer.byteLength(body));
  body += `${index + 1} 0 obj\n${object}\nendobj\n`;
}
const xref = Buffer.byteLength(body);
body += `xref\n0 5\n0000000000 65535 f \n${offsets.map(at => String(at).padStart(10, "0") + " 00000 n \n").join("")}trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
const task = getDocument({ data: new Uint8Array(Buffer.from(body)) });
try {
  const doc = await task.promise;
  const page = await doc.getPage(1), scale = 4;
  const viewport = page.getViewport({ scale });
  const canvas = createCanvas(viewport.width, viewport.height);
  const context = canvas.getContext("2d");
  await page.render({ canvasContext: context, viewport, background: "white" }).promise;
  const actual = context.getImageData(0, 0, canvas.width, canvas.height).data;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${viewport.width}" height="${viewport.height}" viewBox="0 0 ${hud}"><rect width="100%" height="100%" fill="white"/><path d="${fixture.segments.map(segment => segment.join(" ")).join(" ")}" fill="none" stroke="black" stroke-width="${fixture.stroke}" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
  const expected = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
  let joined = 0, matching = 0;
  for (let at = 0; at < actual.length; at += 4) {
    const pdfPaint = actual[at] < 128, svgPaint = expected[at] < 128;
    joined += Number(pdfPaint || svgPaint);
    matching += Number(pdfPaint && svgPaint);
  }
  const overlap = matching / joined;
  console.log(JSON.stringify({ operation: broken ? "old-close" : "restore", joined, matching, overlap }));
  assert.ok(overlap > fixture.minimumOverlap, "The PDF quadratic must continue from its closed subpath start");
} finally {
  await task.destroy();
}
