/** 🖼️ Independently checks the full-resolution image, soft mask and PDF placement. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { createCanvas, loadImage, PDFDocument } from "@napi-rs/canvas";
import { blake3 } from "@noble/hashes/blake3.js";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import sharp from "sharp";

const [fixture, output, kind, ownerFolder] = process.argv.slice(2);
const owner = kind === "--owner" || kind === "--owner-placed";
const placed = kind === "--placed" || kind === "--owner-placed";
const mounted = kind === "--prepare-owner" ? undefined : kind === "--placed" ? ownerFolder : kind;
const law = JSON.parse(await readFile(fixture, "utf8"));
const [width, height] = law.pixels;
const source = Buffer.alloc(width * height * 4);
for (const {bounds: [x, y, w, h], rgba} of law.swatches) {
  const values = Buffer.from(rgba);
  for (let row = y; row < y + h; row++) source.fill(values, (row * width + x) * 4, (row * width + x + w) * 4);
}
const png = await sharp(source, { raw: { width, height, channels: 4 } }).png().toBuffer();
const roundtrip = await sharp(png).ensureAlpha().raw().toBuffer();
assert.deepEqual(roundtrip, source);
await mkdir(output, { recursive: true });
await writeFile(join(output, "full-sheet.png"), png);
if (kind === "--prepare-owner") {
  const folder = join(output, "a4-owner");
  await mkdir(folder, { recursive: true });
  await writeFile(join(folder, "owner-input.png"), png);
  await writeFile(join(folder, "owner-expected.rgba"), source);
}
await writeFile(join(output, "full-sheet-address.txt"), "blake3:" + Buffer.from(blake3(png)).toString("hex"));

const reference = new PDFDocument();
const [pageWidth, pageHeight] = law.page;
const b = law.bleed;
const scale = Math.min(pageWidth / width, pageHeight / height);
const drawn = placed ? [width * scale, height * scale] : [pageWidth, pageHeight];
const position = [(pageWidth - drawn[0]) / 2, (pageHeight - drawn[1]) / 2];
const context = reference.beginPage(pageWidth + 2 * b, pageHeight + 2 * b);
context.drawImage(await loadImage(png), b, b, pageWidth, pageHeight);
reference.endPage();
const pdfData = owner ? await ownerPdf(ownerFolder, pageWidth, pageHeight, b, width, height, drawn, position)
  : mounted ? await readFile(mounted) : Buffer.from(reference.close());
const makeCanvas = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas").createCanvas;
const doc = getDocument({ data: new Uint8Array(pdfData), stopAtErrors: true });
try {
  const pdf = await doc.promise;
  assert.equal(pdf.numPages, 1);
  const page = await pdf.getPage(1);
  const view = page.getViewport({ scale: 1 });
  for (const [actual, expected] of [[view.width, pageWidth + 2 * b], [view.height, pageHeight + 2 * b]]) assert.ok(Math.abs(actual - expected) < (mounted ? 0.001 : 1));
  const { fnArray, argsArray } = await page.getOperatorList();
  const paint = fnArray.indexOf(OPS.paintImageXObject);
  const image = argsArray[paint];
  assert.deepEqual(image.slice(1, 3), law.pixels);
  if (placed) {
    const transform = argsArray[fnArray.lastIndexOf(OPS.transform, paint - 1)];
    assert.ok(position[1] > 0);
    const expected = [...drawn.slice(0, 1), 0, 0, drawn[1], ...position];
    assert.ok(transform.every((value, i) => Math.abs(value - expected[i]) < 0.0001), "PDF.js image transform retains exact contain placement");
    const clip = pdfData.toString("latin1").match(/q ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+) re W n\nq [^\n]+ \/Im0 Do Q/u);
    assert.ok(clip && clip.slice(1).map(Number).every((value, i) => Math.abs(value - [...position, ...drawn][i]) < 0.0001),
      "The contained image has its source card clip in trim coordinates");
  }
  const canvas = makeCanvas(Math.ceil(view.width), Math.ceil(view.height));
  const ctx = canvas.getContext("2d");
  await page.render({ canvasContext: ctx, viewport: view, background: "rgb(255,255,255)" }).promise;
  for (const { pixel: [x, y], paper } of law.samples) {
    const actual = ctx.getImageData(Math.floor(b + position[0] + x * drawn[0] / width), Math.floor(b + position[1] + y * drawn[1] / height), 1, 1).data;
    assert.ok(actual.every((value, i) => Math.abs(value - paper[i]) <= 2), `composited pixel at ${x},${y}: ${actual} ≠ ${paper}`);
  }
  assert.deepEqual([...ctx.getImageData(1, 200, 1, 1).data], [255, 255, 255, 255]);
  if (mounted) {
    const matches = [...pdfData.toString("latin1").matchAll(/\/Subtype \/Image \/Width (\d+) \/Height (\d+) \/ColorSpace \/(DeviceRGB|DeviceGray)[^]*?\/Length (\d+) >>\nstream\n/gu)];
    assert.equal(matches.length, 2);
    for (const [, w, h, color, length] of matches) {
      assert.deepEqual([Number(w), Number(h)], law.pixels);
      assert.equal(Number(length), width * height * (color === "DeviceRGB" ? 3 : 1));
    }
    const dictionary = pdfData.toString("latin1").match(/\/Type \/Page\b[^]*?endobj/u)[0];
    const trim = dictionary.match(/\/TrimBox \[([^\]]+)\]/u)[1].split(/\s+/u).map(Number);
    assert.ok(trim.every((value, index) => Math.abs(value - [b, b, pageWidth + b, pageHeight + b][index]) < 0.001));
    for (const row of law.samples) {
      const px = row.pixel[1] * width + row.pixel[0];
      const stream = (match, stride) => pdfData.subarray(match.index + match[0].length + px * stride, match.index + match[0].length + (px + 1) * stride);
      assert.deepEqual([...stream(matches[0], 3), ...stream(matches[1], 1)], row.source);
    }
  }
  console.log(`${owner ? "Stream owner reference" : mounted ? "Layout" : "Skia reference"} PDF preserves full-sheet color, opacity, and white bleed.`);
} finally { await doc.destroy(); }

async function ownerPdf(ownerFolder, pageWidth, pageHeight, offset, width, height, drawn, position) {
  const rgb = await readFile(join(ownerFolder, "owner-rgb.raw"));
  const alpha = await readFile(join(ownerFolder, "owner-alpha.raw"));
  assert.equal(rgb.length, width * height * 3);
  assert.equal(alpha.length, width * height);
  const media = `[0 0 ${pageWidth + 2 * offset} ${pageHeight + 2 * offset}]`;
  const trim = `[${offset} ${offset} ${pageWidth + offset} ${pageHeight + offset}]`;
  const imageMatrix = `${drawn[0]} 0 0 ${drawn[1]} ${position[0]} ${position[1]}`;
  const paint = `q 1 0 0 1 ${offset} ${offset} cm\nq ${position.join(" ")} ${drawn.join(" ")} re W n\nq ${imageMatrix} cm /Im0 Do Q\nQ\nQ\n`;
  const stream = (dict, body) => Buffer.concat([Buffer.from(`<< ${dict}/Length ${body.length} >>\nstream\n`), body, Buffer.from("\nendstream")]);
  const image = (color, mask, body) => stream(`/Type /XObject /Subtype /Image /Width ${width} /Height ${height} /ColorSpace /${color} /BitsPerComponent 8 /Interpolate true ${mask}`, body);
  const objects = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    `<< /Type /Page /Parent 2 0 R /MediaBox ${media} /TrimBox ${trim} /BleedBox ${media} /Resources << /XObject << /Im0 5 0 R >> >> /Contents 4 0 R >>`,
    stream("", Buffer.from(paint)),
    image("DeviceRGB", "/SMask 6 0 R ", rgb),
    image("DeviceGray", "", alpha)
  ];
  const pieces = [Buffer.from("%PDF-1.4\n")];
  const offsets = [0];
  let length = pieces[0].length;
  for (const [index, object] of objects.entries()) {
    offsets.push(length);
    const bytes = Buffer.concat([Buffer.from(`${index + 1} 0 obj\n`), Buffer.from(object), Buffer.from("\nendobj\n")]);
    pieces.push(bytes);
    length += bytes.length;
  }
  const lines = offsets.slice(1).map(offset => `${String(offset).padStart(10, "0")} 00000 n \n`).join("");
  pieces.push(Buffer.from(`xref\n0 ${offsets.length}\n0000000000 65535 f \n${lines}trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  return Buffer.concat(pieces);
}
