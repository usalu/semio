/** 🖼️ Independently checks A4 resident-size loss and clipped forward paint. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import sharp from "sharp";

const [fixture, choice, output] = process.argv.slice(2);
const stream = choice === "--prepare" ? undefined : choice;
const law = JSON.parse(await readFile(fixture, "utf8"));
const print = law.print;
const samples = print.points.map(points => Math.ceil(points * (print.dpi / 72) - 1e-6));
assert.deepEqual(samples, print.output);
const ratio = Math.sqrt(print.budget / (samples[0] * samples[1]));
assert.deepEqual(samples.map(side => Math.floor(side * ratio)), print.resident);
const width = samples[0];
const bars = Buffer.alloc(width);
for (let x = 0; x < width; x++) bars[x] = (x % 2) * 255;
const reduced = await sharp(bars, { raw: { width, height: 1, channels: 1 } }).resize(print.resident[0], 1, { fit: "fill", kernel: "linear" }).greyscale().raw().toBuffer();
assert.equal(reduced.length, print.resident[0]);
assert.ok([...reduced].some(value => value > 0 && value < 255), "reduction loses the authored one-pixel contrast");

const axisCoverage = (side, at) => Math.min(1, Math.max(0, side - at));
for (const { pixel: [x, y], source, paper } of law.flat.samples) {
  const scale = law.flat.scale;
  const coverage = axisCoverage(law.flat.points[0] * scale, x) * axisCoverage(law.flat.points[1] * scale, y);
  const clipped = Buffer.from([...source.slice(0, 3), Math.round(source[3] * coverage)]);
  const raw = { width: 1, height: 1, channels: 4 };
  const expected = await sharp(Buffer.from([255, 255, 255, 255]), { raw })
    .composite([{ input: clipped, raw }]).ensureAlpha().raw().toBuffer();
  assert.ok(expected.every((value, i) => Math.abs(value - paper[i]) <= 1), `pixel ${x},${y}: ${expected} ≠ ${paper}`);
}

if (choice === "--prepare") {
  await mkdir(output, { recursive: true });
  const [width, height] = law.precise.source;
  const source = Buffer.alloc(width * height * 4);
  const stripes = [[239, 31, 42, 255], [14, 175, 71, 255], [18, 52, 219, 128], [249, 7, 130, 0]];
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    Buffer.from(stripes[(x >= 3 ? 1 : 0) + (y >= 3 ? 2 : 0)]).copy(source, (y * width + x) * 4);
  }
  await writeFile(`${output}/forward-input.png`, await sharp(source, { raw: { width, height, channels: 4 } }).png().toBuffer());
}

if (stream) {
  const bytes = await readFile(stream);
  let density;
  for (let at = 8; at + 12 <= bytes.length;) {
    const length = bytes.readUInt32BE(at);
    if (bytes.toString("ascii", at + 4, at + 8) === "pHYs") {
      density = [bytes.readUInt32BE(at + 8), bytes.readUInt32BE(at + 12), bytes[at + 16]];
    }
    at += length + 12;
  }
  assert.deepEqual(density, [print.pixelsPerMetre, print.pixelsPerMetre, 1]);
  const { data, info } = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([info.width, info.height], law.precise.source);
  const closeTo = (x, y, expected) => {
    const actual = data.subarray((y * info.width + x) * 4, (y * info.width + x) * 4 + 4);
    assert.ok(actual.every((value, i) => Math.abs(value - expected[i]) <= 1), `stream pixel ${x},${y}: ${actual} ≠ ${expected}`);
  };
  closeTo(1, 1, [239, 31, 42, 255]);
  closeTo(4, 1, [14, 175, 71, 255]);
  closeTo(1, 3, [136, 153, 237, 255]);
  closeTo(4, 3, [255, 255, 255, 255]);
}
console.log("A4 budget loss and forward PNG color, opacity, and fractional trim verified with Sharp.");
