import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";

const side = 16;
const background = [20, 40, 60, 255];
type Write = { x: number; y: number; width: number; height: number; runs: [number, number][]; color: number[] };
const a: Write = { x: 2, y: 2, width: 12, height: 12, runs: Array.from({ length: 12 }, (_, row) => [row * 13, 1]), color: [200, 0, 0, 255] };
const b: Write = { x: 0, y: 7, width: 16, height: 3, runs: [[0, 16], [16, 4], [36, 6]], color: [0, 200, 0, 255] };

const word = (value: number) => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value);
  return bytes;
};
const pixels = (write: Write) => write.runs.flatMap(([start, length]) => Array.from({ length }, (_, offset) => (write.y + Math.floor((start + offset) / write.width)) * side + write.x + ((start + offset) % write.width)));
const paint = (base: Buffer, write: Write) => {
  const out = Buffer.from(base);
  for (const index of pixels(write)) out.set(write.color, index * 4);
  return out;
};
const key = (image: Buffer) => {
  const length = (value: number, bytes = 8) => {
    const long = Buffer.alloc(8);
    long.writeBigUInt64LE(BigInt(value));
    return long.subarray(0, bytes);
  };
  const hash = createHash("sha256");
  for (const field of [Buffer.from("stdio.semio.image"), length(side, 4), length(side, 4), Buffer.from([1, 8]), length(1), length(0, 4), image, length(0, 1), length(0)]) hash.update(length(field.length)).update(field);
  return `image-${hash.digest("hex").slice(0, 16)}`;
};
const wire = (write: Write) => ({
  x: write.x,
  y: write.y,
  width: write.width,
  height: write.height,
  runs: Buffer.concat(write.runs.flatMap(([start, length]) => [word(start), word(length)])).toString("base64"),
  samples: Buffer.from(pixels(write).flatMap(() => write.color)).toString("base64"),
});

const base = Buffer.from(Array.from({ length: side * side }, () => background).flat());
const afterA = paint(base, a);
const afterBoth = paint(afterA, b);
const undone = paint(base, b);
const inverseApplied = Buffer.from(afterBoth);
for (const index of pixels(a)) inverseApplied.set(background, index * 4);
writeFileSync(process.argv[2]!, `${JSON.stringify({ side, background, a: wire(a), b: wire(b), keys: { base: key(base), afterA: key(afterA), afterBoth: key(afterBoth), undone: key(undone), inverseApplied: key(inverseApplied) } }, null, 2)}\n`);
