import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";

const path = "🧰️framework/🔨️modules/🔲️pixels/✍️editing/🧪️tests/🧫️fixtures/🔣️.json";
const rows = JSON.parse(await readFile(path, "utf8")).floodSelections;
for (const row of rows) {
  const { width, height, pixels } = row.image;
  const seed = row.seed[1] * width + row.seed[0];
  const start = pixels.slice(seed * 4, seed * 4 + 4);
  const seen = new Uint8Array(width * height), result = new Uint8Array(width * height);
  const queue = [seed]; seen[seed] = 1;
  for (let at = 0; at < queue.length; at++) {
    const index = queue[at], amount = row.selection?.[index] ?? 255;
    if (!amount || start.some((value: number, channel: number) => Math.abs(value - pixels[index * 4 + channel]) > row.tolerance)) continue;
    result[index] = amount;
    const x = index % width, y = Math.floor(index / width);
    for (const [nx, ny] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) {
      if (nx < 0 || nx >= width || ny < 0 || ny >= height) continue;
      const next = ny * width + nx;
      if (!seen[next]) { seen[next] = 1; queue.push(next); }
    }
  }
  assert.deepEqual([...result], row.expected, row.name);
  const raster = await sharp(Buffer.from(result), { raw: { width, height, channels: 1 } }).png().raw().toBuffer();
  assert.deepEqual([...raster], [...result].flatMap(value => [value, value, value]), `${row.name}: Sharp mask round trip`);
}
const mask = JSON.parse(await readFile(join(import.meta.dir, "wand-borrowed-mask.fixture.json"), "utf8"));
const coverage = mask.rgba.map(([r, g, b, a]: number[]) => Math.round((0.2126 * r + 0.7152 * g + 0.0722 * b) * a / 255));
assert.deepEqual(coverage, mask.normalizedCoverage);
const maskPixels = Buffer.from(mask.rgba.flat());
const decoded = await sharp(maskPixels, { raw: { width: mask.width, height: mask.height, channels: 4 } }).png().ensureAlpha().raw().toBuffer();
assert.deepEqual(decoded, maskPixels);
console.log(`Independent BFS and Sharp mask round-trip passed ${rows.length} shared flood cases`);
