import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createCanvas} from "@napi-rs/canvas";
import {join} from "node:path";
import {XMLParser} from "fast-xml-parser";
import {getDocument} from "pdfjs-dist/legacy/build/pdf.mjs";
import sharp from "sharp";

const [fixturePath, exportFolder] = process.argv.slice(2);
const {fractionalTrim: fixture} = JSON.parse(await readFile(fixturePath, "utf8"));
const [width, height] = fixture.pixels;
const scale = 2;
const canvas = createCanvas(width * scale, height * scale);
const context = canvas.getContext("2d");
context.scale(scale, scale);
context.fillStyle = "white";
context.fillRect(0, 0, width, height);
context.beginPath();
context.rect(0, 0, ...fixture.points);
context.clip();
for (const {kind, bounds, fill} of fixture.frames) {
  const [r, g, b, a] = fill;
  const color = `rgba(${r * 255}, ${g * 255}, ${b * 255}, ${a})`;
  if (kind === "image") {
    const source = createCanvas(1, 1);
    const pixel = source.getContext("2d");
    pixel.fillStyle = color;
    pixel.fillRect(0, 0, 1, 1);
    context.drawImage(source, ...bounds);
  } else {
    context.fillStyle = color;
    context.fillRect(...bounds);
  }
}
const rgba = context.getImageData(0, 0, canvas.width, canvas.height).data;

const actual = exportFolder ? await sharp(join(exportFolder, "fractional-trim.png")).ensureAlpha().raw().toBuffer({resolveWithObject: true}) : undefined;
if (exportFolder) {
  const data = new Uint8Array(await readFile(join(exportFolder, "fractional-trim.pdf")));
  const pdf = await getDocument({data}).promise;
  try {
    assert.deepEqual((await pdf.getPage(1)).view, [0, 0, ...fixture.points]);
  } finally {
    await pdf.destroy();
  }
  const {svg} = new XMLParser({ignoreAttributes: false}).parse(await readFile(join(exportFolder, "fractional-trim.svg"), "utf8"));
  assert.deepEqual(svg["@_viewBox"].split(/\s+/).map(Number), [0, 0, ...fixture.points]);
  assert.deepEqual([svg["@_width"], svg["@_height"]], fixture.points.map(side => `${side}pt`));
  assert.equal(svg["@_overflow"], "hidden");
}
if (actual) assert.deepEqual([actual.info.width, actual.info.height], fixture.pixels);
for (const {at: [x, y], rgba: expected} of fixture.cornerPixels) {
  const offsets = [0, 1, canvas.width, canvas.width + 1];
  const base = y * scale * canvas.width + x * scale;
  const reference = expected.map((_, channel) => Math.round(offsets.reduce((sum, at) => sum + rgba[(base + at) * 4 + channel], 0) / offsets.length));
  assert.deepEqual(reference, expected, `independent raster at ${x},${y}`);
  if (actual) {
    const at = (y * width + x) * 4;
    assert.deepEqual([...actual.data.subarray(at, at + 4)], reference, `exported raster at ${x},${y}`);
  }
}
