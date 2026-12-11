/** 🖱️ Tests the viewport and edit oracles used by the WGPU Drawing gesture probe. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { clearedRectangle, drawingGestureCorners, drawingShapeAdditions, paintedRectangle, rectanglePaintWitness } from "./wgpu-drawing-gesture.mjs";

assert.deepEqual(drawingGestureCorners([80, 90, 400, 300], { x: 20, y: 30, width: 650, height: 500 }), {
  start: [252, 216], end: [308, 261],
  witness: { width: 650, height: 500, start: [232, 186], end: [288, 231] },
});
assert.throws(() => drawingGestureCorners([-100, 0, 100, 100], { x: 20, y: 30, width: 650, height: 500 }), /viewport/);
assert.deepEqual(drawingShapeAdditions(["a", "a", "b"], ["a", "shape", "b", "a"]), ["shape"]);
assert.equal(drawingShapeAdditions(["a", "a"], ["a", "shape"]), null);
assert.deepEqual(drawingShapeAdditions(["a"], ["a"]), []);

const sharp = createRequire(import.meta.url)("sharp");
const painted = shapes => sharp(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="160" height="140"><rect width="160" height="140" fill="white"/>' + shapes + '</svg>')).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
const before = await painted("");
const bounds = { width: 160, height: 140, start: [40, 35], end: [110, 90] };
const goldRect = '<rect x="40" y="35" width="70" height="55" fill="#fabf24" fill-opacity="0.16" stroke="#fabf24" stroke-opacity="0.95" stroke-width="1.5"/>';
const projected = rectanglePaintWitness(before, await painted(goldRect), bounds);
assert.ok(paintedRectangle(projected));
assert.ok(clearedRectangle(rectanglePaintWitness(before, before, bounds)));
assert.ok(!paintedRectangle(rectanglePaintWitness(before, await painted(goldRect.replace('fill-opacity="0.16"', 'fill-opacity="0"')), bounds)), "gold outlines alone do not witness the Drawing preview");
assert.ok(!paintedRectangle(rectanglePaintWitness(before, await painted('<circle cx="40" cy="35" r="7" fill="#fabf24"/><circle cx="110" cy="90" r="7" fill="#fabf24"/>'), bounds)), "two gold corner decorations do not witness the rectangle");
assert.ok(!paintedRectangle(rectanglePaintWitness(before, await painted(goldRect + '<rect width="160" height="140" fill="#fabf24" opacity="0.2"/>'), bounds)), "a broad gold repaint fails the outside controls");

const launcher = readFileSync(new URL("./wgpu-published-browser.py", import.meta.url), "utf8");
const journey = readFileSync(new URL("./browser-journey.mjs", import.meta.url), "utf8");
assert.match(launcher, /"demo-drawing-retirement": \["--drawing-retirement"\]/);
assert.match(launcher, /assert mode != "demo-drawing-retirement" or current/);
assert.match(journey, /drawingRetirement \|\| process\.env\.SEMIO_WGPU_REQUIRE_CURRENT === "1"/);
assert.match(journey, /runDrawingRetirement\(/);
assert.match(journey, /document\.elementFromPoint/);
assert.match(journey, /drawingRetirement\) await submitDocumentCommand\("addPage"\)/);
