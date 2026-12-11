import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { gestureCornerWitness } from "./browser-drawing-gesture.mjs";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const fixture = JSON.parse(readFileSync(new URL("./browser-drawing-gesture.json", import.meta.url), "utf8"));
const [width, height] = fixture.canvas;
const render = rect => {
  const shape = rect ? `<rect x="${rect[0]}" y="${rect[1]}" width="${rect[2]}" height="${rect[3]}" fill="none" stroke="black" stroke-width="2"/>` : "";
  return sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="100%" height="100%" fill="white"/>${shape}</svg>`)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
};
const before = await render(null);
for (const row of fixture.cases) {
  const witness = gestureCornerWitness(before, await render(row.rect), { width, height, start: fixture.start, end: fixture.end });
  assert.equal(witness.start >= 4 && witness.end >= 4, row.matches, row.name);
}
assert.throws(() => gestureCornerWitness(before, before, { width, height, start: [-1, 10], end: fixture.end }), RangeError);
console.log("Gesture corner witness accepts correct shape and rejects shifted and scaled framing regressions.");
