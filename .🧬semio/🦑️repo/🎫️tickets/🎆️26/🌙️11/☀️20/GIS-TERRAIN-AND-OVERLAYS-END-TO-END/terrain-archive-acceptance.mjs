import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { terrainCommand } from "./terrain-command.mjs";

export async function verifyImportedTerrainArchive({ page, editor, pane, overlay, toggle, expected, oldRaster, features, history, replay, modifier, command = terrainCommand }) {
  const selector = '[data-surface-app-id="s.gis.gisterrain@1/*#editor"][data-surface-role="editor"]';
  const originalSession = await editor.getAttribute("data-surface-session-instance-id");
  assert(originalSession, "The exported Terrain has a session instance");
  if (await overlay.getAttribute("data-folded") === "true") await toggle.click();
  const action = id => command(page, id);
  const [saved] = await Promise.all([page.waitForEvent("download", { timeout: 120_000 }), action("exportArtifactDocument").click()]);
  assert.equal(await saved.failure(), null);
  const filename = saved.suggestedFilename(), bytes = await readFile(await saved.path());
  await saved.delete();
  assert(filename.endsWith(".semio-archive") && bytes.length > 1 && bytes[0] === 1, "Terrain export is a versioned document archive");
  const previous = await page.locator(selector).evaluateAll(elements => elements.map(element => element.getAttribute("data-surface-session-instance-id")).filter(Boolean));
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60_000 }), action("importArtifactDocument").click()]);
  await chooser.setFiles({ name: filename, mimeType: "application/octet-stream", buffer: bytes });
  const handle = await page.waitForFunction(({ selector, previous, originalSession }) => {
    for (const element of document.querySelectorAll(selector)) {
      const session = element.getAttribute("data-surface-session-instance-id");
      if (session && session !== originalSession && !previous.includes(session) && element.getClientRects().length) return session;
    }
    return false;
  }, { selector, previous, originalSession }, { timeout: 420_000 });
  const session = await handle.jsonValue();
  await handle.dispose();
  const imported = page.locator(selector + '[data-surface-session-instance-id=' + JSON.stringify(session) + ']');
  await imported.waitFor({ state: "visible", timeout: 120_000 });
  const terrain = imported.locator("xpath=ancestor::*[@data-slot='window-body']");
  const importedOverlay = terrain.locator('[data-slot="window-engagement-overlay"]');
  const requireImported = async () => {
    const visible = await page.locator(selector).evaluateAll(elements => [...new Set(elements.filter(element => element.getClientRects().length && getComputedStyle(element).visibility !== "hidden").map(element => element.getAttribute("data-surface-session-instance-id")))]);
    assert.deepEqual(visible, [session], "Imported Terrain must own the visible editor");
  };
  const inImported = async operation => {
    await requireImported();
    const result = await operation();
    await requireImported();
    return result;
  };
  await inImported(async () => { if (await importedOverlay.getAttribute("data-folded") === "true") await importedOverlay.locator('button[id$=".engagement.toggle"]').click(); });
  const download = () => inImported(async () => {
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 120_000 }), action("exportElevationGrid").click()]);
    try { assert.equal(file.suggestedFilename(), "terrain-elevation.asc"); assert.equal(await file.failure(), null); return await readFile(await file.path(), "utf8"); }
    finally { await file.delete(); }
  });
  const importedFeatures = terrain.locator('[data-slot="terrain-feature-list"] li');
  await inImported(async () => { await importedFeatures.filter({ hasText: "Institut de Botanique" }).waitFor({ state: "attached", timeout: 120_000 }); assert.deepEqual((await importedFeatures.allTextContents()).toSorted(), features); });
  assert.equal(await download(), expected, "Imported archive restores exact raster bytes");
  const restored = await inImported(history);
  await inImported(() => replay("undo", `${modifier}+z`));
  assert.equal(await download(), oldRaster, "Imported history Undo restores the previous raster");
  await inImported(() => replay("redo", `${modifier}+Shift+z`));
  assert.equal(await download(), expected, "Imported history Redo restores the exact raster");
  return { filename, bytes: bytes.length, session, features: features.length, history: restored.actionIds, undo: true, redo: true };
}
