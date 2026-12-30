import { expect, test } from "bun:test";
import fixture from "./raster-move.fixture.json" with { type: "json" };
import { moveOracle } from "./raster-move-gate.ts";
test("Sharp composition matches an independent two-layer pixel oracle before and after the move", async () => {
  const [width, height] = fixture.canvas;
  for (const dx of [0, fixture.delta[0]]) {
    const expected = Buffer.alloc(width! * height! * 4);
    for (const [layer, offset] of [[fixture.lower, 0], [fixture.upper, dx]] as const) {
      const [w, h] = layer.size, left = (width! - w!) / 2 + offset!, top = (height! - h!) / 2;
      for (let y = 0; y < h!; y++) for (let x = 0; x < w!; x++) expected.set(layer.rgba, ((top + y) * width! + left + x) * 4);
    }
    expect((await moveOracle(dx!)).equals(expected)).toBe(true);
  }
  expect((await moveOracle(0)).equals(await moveOracle(fixture.delta[0]!))).toBe(false);
});
