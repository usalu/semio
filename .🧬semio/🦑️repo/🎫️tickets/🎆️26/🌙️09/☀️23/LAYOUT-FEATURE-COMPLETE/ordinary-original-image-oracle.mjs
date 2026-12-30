/** 🖼️ Verifies distinct print placements with Skia, Sharp, and Poppler. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { createCanvas, loadImage, PDFDocument } from "@napi-rs/canvas";
import { blake3 } from "@noble/hashes/blake3.js";
import sharp from "sharp";

const [editor, mounted] = process.argv.slice(2);
const law = JSON.parse(await readFile(join(editor, "⚙️engine/📤️export/🖼️original-image/ordinary-preview.json")));
const fixture = JSON.parse(await readFile(join(editor, "🧪️tests/🔬️unit/card-original.json")));
const source = { original: Buffer.from(fixture.original), preview: Buffer.from(fixture.otherPreview.split(",").at(-1), "base64") };
const address = bytes => "blake3:" + Buffer.from(blake3(bytes)).toString("hex");
assert.equal(address(source.original), fixture.hash);
assert.notEqual(address(source.preview), fixture.hash);
const { page, bounds, sample, outside, paper } = law.placement;

async function renderSource(bytes, kind) {
  if (kind === "pdf") {
    const poppler = spawnSync("pdftoppm", ["-r", "72", "-singlefile", "-png", "-"], { input: bytes });
    assert.ifError(poppler.error);
    assert.equal(poppler.status, 0, poppler.stderr.toString());
    bytes = poppler.stdout;
  }
  return sharp(bytes, { density: 72 }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
}

async function reference(kind, sourceName) {
  const input = source[sourceName];
  if (kind === "svg") {
    const [x, y, width, height] = bounds;
    return Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${page[0]}pt" height="${page[1]}pt"><rect width="100%" height="100%" fill="white"/><image x="${x}" y="${y}" width="${width}" height="${height}" preserveAspectRatio="none" href="data:image/png;base64,${input.toString("base64")}"/></svg>`);
  }
  const pdf = kind === "pdf" ? new PDFDocument() : null;
  const canvas = pdf === null ? createCanvas(...page) : null;
  const ctx = pdf === null ? canvas.getContext("2d") : pdf.beginPage(...page);
  ctx.fillStyle = "white";
  ctx.fillRect(0, 0, ...page);
  ctx.drawImage(await loadImage(input), ...bounds);
  if (pdf === null) return canvas.toBuffer("image/png");
  pdf.endPage();
  return Buffer.from(pdf.close());
}

function pixel({ data, info }, [x, y]) {
  const at = (y * info.width + x) * info.channels;
  return [...data.subarray(at, at + info.channels)];
}

const formats = ["pdf", "svg", "png"];
for (const item of law.mounted.filter(item => item.expected !== "refuse")) {
  for (const kind of formats) {
    const referenceBytes = await reference(kind, item.expected);
    const expected = await renderSource(referenceBytes, kind);
    assert.deepEqual([expected.info.width, expected.info.height], page);
    assert.deepEqual(pixel(expected, sample), law.placement[item.expected], `${kind} ${item.case} reference source`);
    assert.deepEqual(pixel(expected, outside), paper);
    if (mounted) {
      const actual = await renderSource(await readFile(join(mounted, `${item.case}.${kind}`)), kind);
      assert.deepEqual([actual.info.width, actual.info.height], page);
      assert.deepEqual([pixel(actual, sample), pixel(actual, outside)], [pixel(expected, sample), pixel(expected, outside)]);
    }
  }
}
console.log(`${mounted ? "Mounted and reference" : "Reference"} PDF, SVG, and PNG preserve the red Original or blue preview and unchanged white paper.`);
