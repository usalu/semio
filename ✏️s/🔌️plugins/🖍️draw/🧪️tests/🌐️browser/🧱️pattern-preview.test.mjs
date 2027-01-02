import assert from "node:assert/strict";
import test from "node:test";
import { createCanvas } from "@napi-rs/canvas";
import { assertPatternPreviewV1, patternInteriorV1 } from "./🧱️pattern-preview.mjs";
import fixture from "./🧱️pattern-preview.json" with { type: "json" };

test("separates a painted pattern thumbnail from blank and swapped previews", async () => {
  const canvas = createCanvas(fixture.edge, fixture.edge * fixture.height / fixture.width);
  const context = canvas.getContext("2d");
  await assert.rejects(assertPatternPreviewV1(canvas.toBuffer("image/png")), /colour or alpha/u);
  const paint = (left, right) => [left, right].forEach((colour, part) => {
    context.fillStyle = `rgb(${colour.slice(0, 3).join(",")})`;
    context.fillRect(part * canvas.width / 2, 0, canvas.width / 2, canvas.height);
  });
  paint(fixture.right, fixture.left);
  await assert.rejects(assertPatternPreviewV1(canvas.toBuffer("image/png")), /colour or alpha/u);
  paint(fixture.left, fixture.right);
  assert.deepEqual(await assertPatternPreviewV1(canvas.toBuffer("image/png")), { width: 48, height: 24 });
});

test("distinguishes a painted fill from a source image outside the shape", async () => {
  const canvas = createCanvas(200, 120);
  const context = canvas.getContext("2d");
  const paint = (colour, x, y, width, height) => {
    context.fillStyle = `rgb(${colour.slice(0, 3).join(",")})`;
    context.fillRect(x, y, width, height);
  };
  paint(fixture.left, 4, 20, 20, 20);
  paint(fixture.right, 24, 20, 20, 20);
  const samples = () => patternInteriorV1(canvas.toBuffer("image/png"));
  assert.deepEqual(await samples(), [false, false]);
  paint(fixture.left, 110, 40, 15, 20);
  assert.deepEqual(await samples(), [true, false]);
  paint(fixture.right, 133, 40, 15, 20);
  assert.deepEqual(await samples(), [true, true]);
});
