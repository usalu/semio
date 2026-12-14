import assert from "node:assert/strict";

export function assertSingleTerrainImport(before, after) {
  const count = state => state.actionIds.filter(id => id === "importElevationGridFile").length;
  assert.equal(count(after), count(before) + 1, "One typed Terrain raster import must be published");
}
