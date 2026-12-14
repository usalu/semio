import assert from "node:assert/strict";

export async function verifyImportedMapArchive({ page, action, originalSession, filename, bytes, positions, previousPositionId, inspectPreviousPosition, expectedPosition, inspectPosition, inspectMap, waitForPositions, history, replay, modifier }) {
  assert(originalSession, "The exported Map has a session instance");
  assert(Number.isInteger(positions) && positions > 0, "The archive includes the authored position");
  if (positions > 1) assert(previousPositionId && inspectPreviousPosition, "The previous position identifies the Undo witness");
  const selector = '[data-surface-app-id="s.gis.gismap@1/*#editor"][data-surface-role="editor"]';
  const previous = await page.locator(selector).evaluateAll(elements => elements.map(element => element.getAttribute("data-surface-session-instance-id")).filter(Boolean));
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60_000 }), action.click()]);
  await chooser.setFiles({ name: filename, mimeType: "application/octet-stream", buffer: bytes });
  const handle = await page.waitForFunction(({ selector, previous, originalSession }) => {
    for (const element of document.querySelectorAll(selector)) {
      const session = element.getAttribute("data-surface-session-instance-id");
      if (session && session !== originalSession && !previous.includes(session) && element.getClientRects().length) return session;
    }
    return false;
  }, { selector, previous, originalSession }, { timeout: 120_000 });
  const session = await handle.jsonValue();
  await handle.dispose();
  await page.locator(selector + '[data-surface-session-instance-id=' + JSON.stringify(session) + ']').waitFor({ state: "visible", timeout: 120_000 });
  const requireImportedCanvas = async () => {
    const visible = await page.locator(selector).evaluateAll(elements => [...new Set(elements.filter(element => element.getClientRects().length && getComputedStyle(element).visibility !== "hidden").map(element => element.getAttribute("data-surface-session-instance-id")))]);
    assert.deepEqual(visible, [session], "Imported Map must own the visible canvas");
  };
  const inImportedCanvas = async (operation) => {
    await requireImportedCanvas();
    const result = await operation();
    await requireImportedCanvas();
    return result;
  };
  await inImportedCanvas(inspectMap);
  await inImportedCanvas(() => waitForPositions(positions));
  const restored = await inImportedCanvas(history);
  assert(restored?.canUndo === true, "Map archive must restore Undo availability");
  const restoredPosition = await inImportedCanvas(inspectPosition);
  assert.deepEqual(restoredPosition, expectedPosition, "Map archive must restore the exact position");
  await inImportedCanvas(() => replay("undo", modifier + "+z"));
  await inImportedCanvas(() => waitForPositions(positions - 1));
  if (positions > 1) {
    const previousPosition = await inImportedCanvas(inspectPreviousPosition);
    assert.equal(previousPosition.id, previousPositionId, "Map archive Undo must remove the authored position");
  }
  await inImportedCanvas(() => replay("redo", modifier + "+Shift+z"));
  await inImportedCanvas(() => waitForPositions(positions));
  const redonePosition = await inImportedCanvas(inspectPosition);
  assert.deepEqual(redonePosition, expectedPosition, "Map archive Redo must restore the exact position");
  return { session, positions, position: restoredPosition, history: restored.actionIds, undo: true, redo: true };
}

export async function readMapPosition({ page, shell, inspectMap, ordinal }) {
  const artifact = shell.getByRole("tab", { name: "Artifact", exact: true });
  await artifact.waitFor({ state: "visible", timeout: 90_000 });
  if (await artifact.getAttribute("aria-selected") !== "true") await artifact.click();
  const layer = shell.locator('[id="gis2d-play-document"] [data-slot="tree-item-row"][id="positions"]');
  await layer.waitFor({ state: "visible", timeout: 90_000 });
  if (await layer.getAttribute("aria-expanded") !== "true") await layer.locator('button[aria-expanded]').click();
  const list = shell.locator('[id="gis2d-play-document"] [id="positions"] + [data-slot="tree-item-content"]');
  await list.waitFor({ state: "visible", timeout: 90_000 });
  const rows = list.locator('[data-slot="tree-item-row"]');
  let feature = rows.nth(ordinal - 1);
  if (await list.getAttribute("data-tree-window-total") !== null) {
    feature = list.locator('[data-slot="tree-item-row"][aria-posinset="' + ordinal + '"]');
    const trailing = list.locator(':scope > [data-tree-window-spacer="trailing"]');
    await feature.or(trailing).first().waitFor({ state: "attached", timeout: 90_000 });
    if (await trailing.count()) await trailing.evaluate(spacer => spacer.scrollIntoView({ block: "end" }));
  }
  await feature.waitFor({ state: "visible", timeout: 90_000 });
  const featureId = await feature.getAttribute("id");
  assert(featureId, "The Map Artifact tree publishes the position ID");
  if (!inspectMap) return { id: featureId };
  if (await feature.getAttribute("aria-selected") !== "true") await feature.click();
  await inspectMap();
  const description = name => shell.locator('[data-slot="tree-item-row"][id="gis2d-play-inspector.feature.' + name + '"] [data-slot="tree-description"]');
  await page.waitForFunction(({ id }) => {
    const row = document.querySelector('[data-slot="tree-item-row"][id="gis2d-play-inspector.feature.id"] [data-slot="tree-description"]');
    return row?.textContent?.trim() === id;
  }, { id: featureId }, { timeout: 90_000 });
  const value = async name => (await description(name).innerText({ timeout: 90_000 })).trim();
  const [label, lon, lat] = await Promise.all([value("label"), value("longitude"), value("latitude")]);
  assert(lon && lat && Number.isFinite(Number(lon)) && Number.isFinite(Number(lat)), "Map Inspection publishes numeric coordinates");
  return { id: featureId, label, longitude: Number(lon), latitude: Number(lat) };
}
