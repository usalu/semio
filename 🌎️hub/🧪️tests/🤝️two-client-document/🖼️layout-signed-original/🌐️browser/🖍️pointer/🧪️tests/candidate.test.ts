import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import { inspectGestureCandidateV1 } from "../gesture.mjs";

const sharp = createRequire(import.meta.url)("sharp");

test("retains the exact PNG whose decoded corners passed", async () => {
  const width = 64, height = 64;
  const before = Buffer.alloc(width * height * 4, 255);
  const after = Buffer.from(before);
  for (const [x, y] of [[16, 16], [48, 48]]) {
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
      after[((y + dy) * width + x + dx) * 4] = 0;
    }
  }
  const png = await sharp(after, { raw: { width, height, channels: 4 } }).png().toBuffer();
  let captures = 0;
  const result = await inspectGestureCandidateV1(
    async () => { captures++; return png; },
    (bytes: Buffer) => sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true }),
    { data: before, info: { width, height, channels: 4 } },
    { width, height, start: [16, 16], end: [48, 48], radius: 5 },
  );
  expect(captures).toBe(1);
  expect(result.encoded).toBe(png);
  expect(result.witness.start).toBeGreaterThanOrEqual(4);
  expect(result.witness.end).toBeGreaterThanOrEqual(4);
});
