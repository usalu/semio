import assert from "node:assert/strict";
import { test } from "node:test";
import { terrainSlopeBrowserRaster } from "./terrain-slope-fixture.mjs";
import { terrainElevationFixture } from "./terrain-browser-fixtures.mjs";

test("the browser slope input matches the independent full-grid oracle", async () => {
  const { side, bounds, checksum, squaredChecksum, checkpoints } = await terrainElevationFixture("🔣️.json");
  const raster = await terrainSlopeBrowserRaster(), lines = raster.buffer.toString("utf8").trim().split(/\r?\n/);
  assert.equal(lines[0], `NCOLS ${side}`); assert.equal(lines[1], `NROWS ${side}`);
  assert.equal(lines[2], `XLLCENTER ${bounds[0]}`); assert.equal(lines[3], `YLLCENTER ${bounds[1]}`);
  assert.equal(lines[4], `CELLSIZE ${(bounds[2] - bounds[0]) / (side - 1)}`);
  const rows = lines.slice(6).map(line => line.split(/\s+/).map(Number)).reverse();
  assert.equal(rows.length, side); assert(rows.every(row => row.length === side));
  for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) assert.equal(rows[y][x], 32 + 3 * x - 2 * y);
  for (const [y, x, height] of checkpoints) assert.equal(rows[y][x], height);
  assert.equal(rows.flat().reduce((a, b) => a + b, 0), checksum);
  assert.equal(rows.flat().reduce((a, b) => a + b * b, 0), squaredChecksum);
  assert(raster.buffer.byteLength <= 64 * 1024);
});
