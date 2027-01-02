/** 🧪️ Independent geometry controls for the SVG import pixel oracle. */
import assert from "node:assert/strict";
import { createCanvas } from "@napi-rs/canvas";
import { test } from "node:test";
import { inspectDrawSvgImportRasterV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/📥️svg-roundtrip.mjs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json" with { type: "json" };

test("the imported rectangle must retain every solid-blue pixel and its extent", async () => {
  const make = (left, size=200) => {
    const canvas = createCanvas(size,200);
    const context = canvas.getContext("2d");
    context.fillStyle = "#1f77e0";
    context.fillRect(left,40,120,120);
    return canvas.toBuffer("image/png");
  };
  const verify = bytes => inspectDrawSvgImportRasterV1(bytes, fixture.svg, fixture.colourRgb);
  assert.deepEqual(await verify(make(40)), { width:200,height:200,painted:14400 });
  await assert.rejects(verify(make(41)), /pixel.*differs/u);
  await assert.rejects(verify(make(40,201)), /extent.*differs/u);
});
