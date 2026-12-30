/** 🖨️ Independent PDF/PNG acceptance for a default full-sheet Place Image card. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import sharp from "sharp";
import { PDFDocument, loadImage } from "@napi-rs/canvas";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";

const [fixture, output, plan, mountedPdf, mountedPng] = process.argv.slice(2);
const law = JSON.parse(await readFile(fixture, "utf8"));
const [width, height] = law.source;
const scale = Math.min(...law.page.map((side, i) => side / law.source[i]));
const drawn = law.source.map(side => side * scale);
const position = law.page.map((side, i) => (side - drawn[i]) / 2);
const image = [...position, ...drawn];
assert.ok(position[1] > 0 && position[1] < 0.25, "default contain retains the fractional A4 letterbox");
const close = (actual, expected, tolerance) => assert.ok(
  actual.length === expected.length && actual.every((value, i) => Math.abs(value - expected[i]) <= tolerance),
  `${actual} ≠ ${expected}`,
);
if (plan) {
  const projection = JSON.parse(await readFile(plan, "utf8"));
  close(projection.image, image, 1e-10);
  close(projection.clip, image, 1e-10);
}

const shades = [[239, 31, 42, 255], [14, 175, 71, 255], [18, 52, 219, 128], [249, 7, 130, 0]].map(x => Buffer.from(x));
const rgba = Buffer.alloc(width * height * 4);
for (let y = 0; y < height; y++) {
  const row = y * width;
  const shade = y < Math.floor(height / 2) ? 0 : 2;
  rgba.fill(shades[shade], row * 4, (row + Math.floor(width / 2)) * 4);
  rgba.fill(shades[shade + 1], (row + Math.floor(width / 2)) * 4, (row + width) * 4);
}
const detail = law.detail;
for (let y = detail.top; y < detail.top + detail.height; y++) {
  for (let x = detail.left; x < detail.left + detail.width; x++) {
    const value = (x - detail.left) % detail.period < detail.period / 2 ? 0 : 255;
    const at = (y * width + x) * 4;
    rgba.set([value, value, value, 255], at);
  }
}
await mkdir(output, { recursive: true });
const png = await sharp(rgba, { raw: { width, height, channels: 4 } }).png().toBuffer();
await writeFile(join(output, "placed-full-sheet.png"), png);

function proof(read) {
  for (const {at, rgba} of law.samples) close([...read(...at)], rgba, 2);
  const stripes = Array.from({length: detail.width - 12}, (_, i) => read(detail.left + 6 + i, detail.top + 10)[0]);
  assert.ok(Math.max(...stripes) - Math.min(...stripes) > detail.minimumContrast);
}

const makeCanvas = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas").createCanvas;
const reference = new PDFDocument();
const ctx = reference.beginPage(...law.page);
ctx.drawImage(await loadImage(png), ...image);
reference.endPage();
const bytes = mountedPdf ? await readFile(mountedPdf) : Buffer.from(reference.close());
const document = getDocument({ data: new Uint8Array(bytes), stopAtErrors: true });
try {
  const pdf = await document.promise;
  assert.equal(pdf.numPages, 1);
  const page = await pdf.getPage(1);
  const unit = page.getViewport({ scale: 1 });
  close([unit.width, unit.height], law.page, mountedPdf ? 0.001 : 1);
  const commands = await page.getOperatorList();
  const paint = commands.fnArray.indexOf(OPS.paintImageXObject);
  assert.deepEqual(commands.argsArray[paint].slice(1, 3), law.source);
  if (mountedPdf) {
    const transform = commands.fnArray.lastIndexOf(OPS.transform, paint - 1);
    close(commands.argsArray[transform], [drawn[0], 0, 0, drawn[1], position[0], law.page[1] - drawn[1] - position[1]], 0.001);
  }
  const viewport = page.getViewport({ scale: law.dpi / 72 });
  const canvas = makeCanvas(Math.ceil(viewport.width), Math.ceil(viewport.height));
  const rendered = canvas.getContext("2d");
  await page.render({ canvasContext: rendered, viewport, background: "rgb(255,255,255)" }).promise;
  proof((x, y) => rendered.getImageData(x, y, 1, 1).data);
} finally { await document.destroy(); }

if (mountedPng) {
  const contents = await readFile(mountedPng);
  let density;
  for (let offset = 8; offset + 12 <= contents.length;) {
    const length = contents.readUInt32BE(offset);
    if (contents.toString("ascii", offset + 4, offset + 8) === "pHYs") {
      density = [contents.readUInt32BE(offset + 8), contents.readUInt32BE(offset + 12), contents[offset + 16]];
    }
    offset += length + 12;
  }
  assert.deepEqual(density, [law.pixelsPerMetre, law.pixelsPerMetre, 1]);
  const { data, info } = await sharp(contents).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([info.width, info.height], law.source);
  proof((x, y) => data.subarray((y * info.width + x) * 4, (y * info.width + x + 1) * 4));
}
console.log(`${mountedPdf ? "Layout PDF" : "Skia PDF reference"} preserved A4 printed image geometry, full sample extent, four swatches and fine stripes.`);
