import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { test } from "node:test";
import { comparePaperAndPasteboard } from "./media-oracles.mjs";

const sharp = createRequire(import.meta.url)("sharp");
const geometry = { width: 200, height: 300, frame: { x: 180, y: 120 }, color: [51, 61, 77] };
const capture = ({ width, height, x, y, scale, frameWidth = 0 }) => sharp(Buffer.from(
  `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">
     <rect width="100%" height="100%" fill="#eee7d8"/>
     <g transform="translate(${x} ${y}) scale(${scale})">
       <rect width="200" height="300" fill="#fff"/>
       <rect x="180" y="120" width="${frameWidth}" height="60" fill="#333d4d"/>
     </g>
   </svg>`
)).png().toBuffer();

test("registers paper after viewport and camera changes, and detects an overhang", async () => {
  const before = await capture({ width: 300, height: 360, x: 55, y: 30, scale: 1 });
  const edited = { width: 340, height: 402, x: 72, y: 36, scale: 1.1 };
  const clipped = await comparePaperAndPasteboard(before, await capture({ ...edited, frameWidth: 20 }), geometry);
  assert.equal(clipped.inside, 22 * 66);
  assert.equal(clipped.pasteboard, 0);
  assert.equal(clipped.touchesTrim, true);
  assert.equal(clipped.paintsExpectedPoint, true);

  const overflow = await comparePaperAndPasteboard(before, await capture({ ...edited, frameWidth: 40 }), geometry);
  assert.equal(overflow.inside, clipped.inside);
  assert.equal(overflow.pasteboard, 22 * 66);
  assert.equal(overflow.touchesTrim, true);

  const inset = await comparePaperAndPasteboard(before, await capture({ ...edited, frameWidth: 16 }), geometry);
  assert.equal(inset.pasteboard, 0);
  assert.equal(inset.touchesTrim, false);

  const unpainted = await comparePaperAndPasteboard(before, await capture(edited), geometry);
  assert.equal(unpainted.inside, 0);
  assert.equal(unpainted.paintsExpectedPoint, false);
});
