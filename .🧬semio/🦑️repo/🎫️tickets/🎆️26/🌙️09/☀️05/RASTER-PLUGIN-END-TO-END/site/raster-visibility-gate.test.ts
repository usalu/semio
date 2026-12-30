import { expect, test } from "bun:test";
import fixture from "./raster-move.fixture.json" with { type: "json" };
import { visibilityOracle } from "./raster-visibility-gate.ts";
test("Sharp visibility composites match an independent pixel oracle", async () => {
  const [width, height] = fixture.canvas;
  for (const visible of [false, true]) {
    const expected = Buffer.alloc(width! * height! * 4);
    for (const layer of visible ? [fixture.lower, fixture.upper] : [fixture.lower]) {
      const [w, h] = layer.size, left = (width! - w!) / 2, top = (height! - h!) / 2;
      for (let y = 0; y < h!; y++) for (let x = 0; x < w!; x++) expected.set(layer.rgba, ((top + y) * width! + left + x) * 4);
    }
    expect((await visibilityOracle(visible)).equals(expected)).toBe(true);
  }
  expect((await visibilityOracle(true)).equals(await visibilityOracle(false))).toBe(false);
});
