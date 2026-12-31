import test from "node:test";
import assert from "node:assert/strict";
import { createCanvas } from "@napi-rs/canvas";
import fixture from "./pages-draw-wheel-pixels-dec30.json" with { type: "json" };
import { wheelPixelDistanceV1 } from "./pages-draw-wheel-dec30.mjs";

function frame({ offset = 0, width = 40, blue = 20 } = {}) {
  const canvas = createCanvas(100, 100), context = canvas.getContext("2d");
  context.fillStyle = `rgb(50, 90, ${blue})`;
  context.fillRect(20 + offset, 30, width, 20);
  return canvas.toBuffer("image/png");
}

test("compares visible wheel drift against the independently calculated changed area", async () => {
  for (const row of fixture) assert.equal(await wheelPixelDistanceV1(frame(), frame(row)), row.changed, row.name);
  await assert.rejects(wheelPixelDistanceV1(frame(), createCanvas(1,1).toBuffer("image/png")), /width changed/u);
});
