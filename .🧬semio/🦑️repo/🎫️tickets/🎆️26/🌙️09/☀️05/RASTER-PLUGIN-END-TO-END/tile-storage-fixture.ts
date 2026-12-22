import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";

const side = 64;
const background = [20, 40, 60, 255];
let state = 0x5eed;
const next = (bound: number) => {
  state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
  return (state >>> 8) % bound;
};
const word = (value: number, length: number) => {
  const bytes = Buffer.alloc(8);
  bytes.writeBigUInt64LE(BigInt(value));
  return bytes.subarray(0, length);
};
const key = (pixels: Buffer) => {
  const hash = createHash("sha256");
  for (const field of [Buffer.from("stdio.semio.image"), word(side, 4), word(side, 4), Buffer.from([1, 8]), word(1, 8), word(0, 4), pixels, word(0, 1), word(0, 8)]) hash.update(word(field.length, 8)).update(field);
  return `image-${hash.digest("hex").slice(0, 16)}`;
};
let pixels = Buffer.from(Array.from({ length: side * side }, () => background).flat());
const initialKey = key(pixels);
const edits = Array.from({ length: 24 }, (_, index) => {
  const width = 1 + next(20);
  const height = 1 + next(20);
  const x = next(side - width + 1);
  const y = next(side - height + 1);
  const color = [next(256), next(256), next(256), 255];
  const kept = index % 6 === 5 && width > 2;
  const samples: number[] = [];
  const after = Buffer.from(pixels);
  let [left, top, right, bottom] = [side, side, 0, 0];
  for (let row = 0; row < height; row++)
    for (let column = 0; column < width; column++) {
      const at = ((y + row) * side + x + column) * 4;
      const value = kept && column === 0 ? [...pixels.subarray(at, at + 4)] : color;
      samples.push(...value);
      after.set(value, at);
      if (!after.subarray(at, at + 4).equals(pixels.subarray(at, at + 4))) [left, top, right, bottom] = [Math.min(left, x + column), Math.min(top, y + row), Math.max(right, x + column + 1), Math.max(bottom, y + row + 1)];
    }
  pixels = after;
  return { x, y, width, height, samples: Buffer.from(samples).toString("base64"), changed: [left, top, right - left, bottom - top], key: key(pixels) };
});
writeFileSync(process.argv[2]!, `${JSON.stringify({ side, background, initialKey, edits }, null, 1)}\n`);
