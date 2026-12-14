import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { maximumTerrainBrowserRaster } from "./terrain-browser-fixtures.mjs";
import { verifyImportedTerrainArchive } from "./terrain-archive-acceptance.mjs";

async function fixture(swap) {
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "terrain-archive-test-"));
  const { expected } = await maximumTerrainBrowserRaster(), oldRaster = "NCOLS 1\nNROWS 1\n0\n";
  const archive = join(directory, "document"), raster = join(directory, "elevation");
  await writeFile(archive, Buffer.from([1, 2, 3]));
  let visible = "new", reads = 0, current = expected, event = 0, actions = [], historyReads = 0;
  const download = (path, name) => ({ failure: async () => null, suggestedFilename: () => name, path: async () => path, delete: async () => {} });
  const featureList = { filter: () => ({ waitFor: async () => {} }), allTextContents: async () => ["Institut de Botanique"] };
  const importedPane = { locator: () => ({ click: async () => { await writeFile(raster, current); if (swap === "download") visible = "old"; } }) };
  const importedOverlay = { getAttribute: async () => "false", locator: () => importedPane };
  const terrain = { locator: selector => selector.includes("terrain-feature-list") ? featureList : importedOverlay };
  const surface = { waitFor: async () => {}, locator: () => terrain };
  const page = {
    waitForEvent: async name => name === "filechooser" ? { setFiles: async file => { assert.deepEqual(file.buffer, Buffer.from([1, 2, 3])); } } : ++event === 1 ? download(archive, "terrain.semio-archive") : download(raster, "terrain-elevation.asc"),
    waitForFunction: async () => ({ jsonValue: async () => "new", dispose: async () => {} }),
    locator: selector => selector.includes("data-surface-session-instance-id=") ? surface : { evaluateAll: async () => ++reads === 1 ? ["old"] : [visible] },
  };
  const options = { page, command: (_page, id) => id === "exportElevationGrid" ? importedPane.locator() : { click: async () => {} }, editor: { getAttribute: async () => "old" }, pane: { locator: () => ({ click: async () => {} }) }, overlay: { getAttribute: async () => "false" }, toggle: {}, expected, oldRaster, features: ["Institut de Botanique"], history: async () => { historyReads++; if (swap === "history") visible = "old"; return { actionIds: Array(8).fill("shell.panelToggle") }; }, replay: async action => { actions.push(action); current = action === "undo" && swap !== "unrestored" ? oldRaster : expected; if (swap === action) visible = "old"; }, modifier: "Control" };
  return { options, actions, historyReads: () => historyReads, downloads: () => event, cleanup: () => rm(directory, { recursive: true, force: true }) };
}

test("imported Terrain restores independent raster and replays exact bytes", async () => {
  const value = await fixture();
  try { const result = await verifyImportedTerrainArchive(value.options); assert.equal(result.session, "new"); assert.deepEqual(value.actions, ["undo", "redo"]); }
  finally { await value.cleanup(); }
});

test("rejects an archive whose Undo does not restore the previous raster", async () => {
  const value = await fixture("unrestored");
  try { await assert.rejects(verifyImportedTerrainArchive(value.options), /Undo restores the previous raster/); }
  finally { await value.cleanup(); }
});

for (const stage of ["download", "history", "undo", "redo"]) test(`rejects switching to original session during ${stage}`, async () => {
  const value = await fixture(stage);
  try { await assert.rejects(verifyImportedTerrainArchive(value.options), /Imported Terrain must own the visible editor/); if (stage === "download") assert.equal(value.historyReads(), 0); if (stage === "history") assert.deepEqual(value.actions, []); if (stage === "undo") assert.equal(value.downloads(), 2); if (stage === "redo") assert.equal(value.downloads(), 3); }
  finally { await value.cleanup(); }
});
