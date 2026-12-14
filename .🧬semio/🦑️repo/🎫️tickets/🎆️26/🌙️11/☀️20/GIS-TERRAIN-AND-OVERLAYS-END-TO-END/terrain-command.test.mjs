import assert from "node:assert/strict";
import { test } from "node:test";
import { terrainCommand } from "./terrain-command.mjs";

test("Terrain commands route through their registered category and owner", async () => {
  const calls = [];
  const page = { locator: selector => ({ first() { return this; }, getAttribute: async () => "false", click: async () => calls.push(selector), waitFor: async () => calls.push(`wait:${selector}`) }) };
  await terrainCommand(page, "importElevationGrid").click();
  await terrainCommand(page, "generateTerrainContours").click();
  await terrainCommand(page, "generateTerrainContours").execute();
  assert.deepEqual(calls, ['[data-tab-id="framework.category.command"]:visible', '[data-tab-id="command.category.transfer"]:visible', '[id="command.app.gis.s.gis.gisterrain@1/*#editor.importElevationGrid"]', '[data-tab-id="framework.category.command"]:visible', '[data-tab-id="command.category.document"]:visible', '[id="command.app.gis.s.gis.gisterrain@1/*#editor.generateTerrainContours"]', '[id="command-app.gis.s.gis.gisterrain@1/*#editor.generateTerrainContours-execute"]']);
  calls.length = 0;
  await terrainCommand(page, "exportArtifactDocument").click();
  assert.equal(calls.at(-1), '[id="command.app.gis.s.gis.gisterrain@1/*#editor.exportArtifactDocument"]');
  assert.throws(() => terrainCommand(page, "configureTerrainBrush"));
});
