// 🗺️ Draws the floor plan the house example pins under its model: 8 m × 6 m at 100 px per metre, its centre at (3, 2).
// Usage: node draw-house-plan.mjs
import { existsSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync, crc32 } from "node:zlib";

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, "Cargo.toml"))) root = dirname(root);
const [width, height] = [800, 600];
const pixels = Buffer.alloc((width * 3 + 1) * height, 255);
for (let row = 0; row < height; row++) pixels[row * (width * 3 + 1)] = 0;
const rect = (x0, y0, x1, y1, shade) => {
  // Metres in model axes: x right, y up.
  for (let row = Math.round((5 - y1) * 100); row < Math.round((5 - y0) * 100); row++)
    for (let column = Math.round((x0 + 1) * 100); column < Math.round((x1 + 1) * 100); column++)
      if (row >= 0 && row < height && column >= 0 && column < width) pixels.fill(shade, row * (width * 3 + 1) + 1 + column * 3, row * (width * 3 + 1) + 4 + column * 3);
};
for (let x = -1; x <= 7; x++) rect(x, -1, x + 0.01, 5, 220);
for (let y = -1; y <= 5; y++) rect(-1, y, 7, y + 0.01, 220);
rect(0, -1.4, 6, -1.38, 120);
for (const [x0, y0, x1, y1] of [[0, 0, 1.2, 0.25], [2.2, 0, 6, 0.25], [0, 3.75, 6, 4], [0, 0.25, 0.25, 3.75], [5.75, 0.25, 6, 1.2], [5.75, 2.8, 6, 3.75]]) rect(x0, y0, x1, y1, 40);
rect(5.84, 1.2, 5.91, 2.8, 40);
rect(1.2, 0.25, 1.24, 1.25, 120);
for (const x of [0.2, 5.8]) rect(x - 0.08, -1.28, x + 0.08, -1.12, 40);

const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type), data]);
  const head = Buffer.alloc(4);
  head.writeUInt32BE(data.length);
  const tail = Buffer.alloc(4);
  tail.writeUInt32BE(crc32(body));
  return Buffer.concat([head, body, tail]);
};
const header = Buffer.alloc(13);
header.writeUInt32BE(width, 0);
header.writeUInt32BE(height, 4);
header.set([8, 2, 0, 0, 0], 8);
writeFileSync(
  join(root, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏠️house-plan/🖼️.png"),
  Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(pixels, { level: 9 })), chunk("IEND", Buffer.alloc(0))]),
);
