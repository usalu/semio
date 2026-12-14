import assert from "node:assert/strict";
import { test } from "node:test";
import { assertSingleTerrainImport } from "./terrain-history.mjs";

test("one typed import is required even with unrelated shell events", () => {
  const before = { actionIds: ["importElevationGridFile", "undo"] };
  assert.doesNotThrow(() => assertSingleTerrainImport(before, { actionIds: [...before.actionIds, "openCommand", "importElevationGridFile"] }));
  for (const tail of [[], ["importElevationGridFile", "importElevationGridFile"]]) assert.throws(() => assertSingleTerrainImport(before, { actionIds: [...before.actionIds, ...tail] }));
});
