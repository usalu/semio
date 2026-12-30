import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import sharp from "sharp";
import { changedGuideLineV1 } from "./pages-guide-pixels-dec30.mjs";

const fixture = JSON.parse(await readFile(new URL("./pages-guide-pixels-dec30.json", import.meta.url), "utf8"));
const { width, height, background, guide, distractor, vertical, horizontal } = fixture;
const raw = Buffer.alloc(width * height * 3);
for (let index = 0; index < raw.length; index += 3) raw.set(background, index);
const png = bytes => sharp(bytes, { raw: { width, height, channels: 3 } }).png().toBuffer();
const at = (x, y) => (y * width + x) * 3;

test("persisted guide oracle locates dashed vertical and horizontal lines from independent PNGs", async () => {
  const before = await png(raw);
  const marked = Buffer.from(raw);
  for (let y = 0; y < height; y++) if (y % 7 < 4) marked.set(guide, at(vertical, y));
  for (let x = 0; x < width; x++) if (x % 7 < 4) marked.set(guide, at(x, horizontal));
  const after = await png(marked);
  assert.equal(await changedGuideLineV1(before, after, "x"), vertical);
  assert.equal(await changedGuideLineV1(before, after, "y"), horizontal);
  assert.equal(await changedGuideLineV1(after, after, "x"), undefined);
});

test("small cyan objects and unrelated long strokes do not satisfy the guide oracle", async () => {
  const marked = Buffer.from(raw);
  for (let y = 3; y < 9; y++) for (let x = 5; x < 12; x++) marked.set(guide, at(x, y));
  for (let y = 0; y < height; y++) marked.set(distractor, at(vertical, y));
  assert.equal(await changedGuideLineV1(await png(raw), await png(marked), "x"), undefined);
});
