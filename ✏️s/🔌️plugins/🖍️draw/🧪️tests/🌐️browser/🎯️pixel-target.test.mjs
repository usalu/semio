import assert from "node:assert/strict";
import { test } from "node:test";
import { createCanvas } from "@napi-rs/canvas";
import { renderedColourTargetV1 } from "./🎯️pixel-target.mjs";

test("finds an interior fixture pixel when the drawing is off centre", async () => {
  const canvas = createCanvas(100, 60), context = canvas.getContext("2d");
  context.fillStyle = "#ffffff"; context.fillRect(0, 0, 100, 60);
  context.fillStyle = "#1f77e0"; context.fillRect(70, 10, 20, 20);
  const [x, y] = await renderedColourTargetV1(canvas.toBuffer("image/png"), "#1f77e0");
  assert(x > .7 && x < .9 && y > 1/6 && y < .5);
  await assert.rejects(() => renderedColourTargetV1(canvas.toBuffer("image/png"), "#aa0000"));
});
