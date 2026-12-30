import assert from "node:assert/strict";
import { test } from "node:test";
import { createCanvas } from "@napi-rs/canvas";
import { renderedColourBoundsV1, renderedColourTargetV1, worldPointFromColourBoundsV1 } from "./🎯️pixel-target.mjs";

test("finds an interior fixture pixel when the drawing is off centre", async () => {
  const canvas = createCanvas(100, 60), context = canvas.getContext("2d");
  context.fillStyle = "#ffffff"; context.fillRect(0, 0, 100, 60);
  context.fillStyle = "#1f77e0"; context.fillRect(70, 10, 20, 20);
  const png = canvas.toBuffer("image/png");
  const [x, y] = await renderedColourTargetV1(png, "#1f77e0");
  assert.deepEqual(await renderedColourBoundsV1(png, "#1f77e0"), { left: 70, top: 10, right: 89, bottom: 29 });
  assert(x > .7 && x < .9 && y > 1/6 && y < .5);
  await assert.rejects(() => renderedColourTargetV1(canvas.toBuffer("image/png"), "#aa0000"));
});

test("calibrates a CSS point against rendered and document coordinates at double pixel density", async () => {
  const rgba = createCanvas(200, 120), context = rgba.getContext("2d");
  context.fillStyle = "#1f77e0"; context.fillRect(40, 20, 120, 80);
  const painted = await renderedColourBoundsV1(rgba.toBuffer("image/png"), "#1f77e0");
  const calibration = {
    painted,
    frame: { x: 10, y: 20, width: 100, height: 60, pixelWidth: 200, pixelHeight: 120 },
    world: [[-60, -40], [60, 40]],
  };
  assert.deepEqual(worldPointFromColourBoundsV1(calibration, [60, 50]), [0, 0]);
  assert.deepEqual(worldPointFromColourBoundsV1(calibration, [90, 70]), [60, 40]);
});
