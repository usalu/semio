import { readFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";

const root = import.meta.dir;
const output = process.env.SEMIO_CLIPBOARD_TEST_OUTPUT_DIR;
if (!output) throw new Error("SEMIO_CLIPBOARD_TEST_OUTPUT_DIR is required");
const fixture = JSON.parse(await readFile(join(root, "clipboard-compression-cases.json"), "utf8"));
for (const { id, width, height } of fixture.cases) {
  if (process.env.SEMIO_CLIPBOARD_TEST_CASE && process.env.SEMIO_CLIPBOARD_TEST_CASE !== id) continue;
  const png = await readFile(join(output, `${id}.png`));
  if (png.length > fixture.maxOutput) throw new Error(`${id}: output limit exceeded`);
  const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  if (info.width !== width || info.height !== height || info.channels !== 4) throw new Error(`${id}: dimensions or channels differ`);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const expected = [x & 15, y & 15, (x ^ y) & 15, (x + 3 * y) & 15].map(value => value * 17);
    for (let c = 0; c < 4; c++) if (data[(y * width + x) * 4 + c] !== expected[c]) throw new Error(`${id}: mismatch at ${x},${y}, channel ${c}`);
  }
  console.log(`${id}: ${width}x${height}, ${png.length} bytes, all RGBA bytes match`);
}
