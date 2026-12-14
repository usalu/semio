import assert from "node:assert/strict";
import { test } from "node:test";
import { padTerrainRaster } from "./terrain-browser-fixtures.mjs";

test("padding preserves raster bytes and spans the exact picker boundaries", () => {
  const source = Buffer.from("NCOLS 2\n1 2\n");
  for (const size of [32768, 32769, 65536]) {
    const result = padTerrainRaster(source, size);
    assert.equal(result.length, size);
    assert.deepEqual(result.subarray(0, source.length), source);
    assert(result.subarray(source.length).every(byte => byte === 32));
  }
  for (const invalid of [source.length - 1, 65537, -1, 1.5, NaN]) assert.throws(() => padTerrainRaster(source, invalid));
});
