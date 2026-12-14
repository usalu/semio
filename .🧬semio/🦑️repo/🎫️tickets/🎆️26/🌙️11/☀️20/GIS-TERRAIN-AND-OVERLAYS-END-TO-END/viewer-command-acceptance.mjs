import assert from "node:assert/strict";

export async function primeEditorCommands({ page, shell, editorId, command }) {
  await shell.locator(`[data-role="editor"][data-app-id="${editorId}"]`).waitFor({ state: "visible", timeout: 90_000 });
  const root = shell.locator('[data-tab-id="framework.category.command"]:visible').first();
  await root.waitFor({ state: "visible" });
  const tab = shell.locator('[data-tab-id="command.category.document"]:visible').first();
  if (await tab.count() === 0) await root.click();
  await tab.waitFor({ state: "visible" });
  const panel = shell.locator('[data-slot="panel"][data-anchor="bottom-middle"][data-panel-visible="true"]:visible');
  if (await tab.getAttribute("aria-pressed") !== "true" && await tab.getAttribute("aria-selected") !== "true" || await panel.count() === 0) await tab.click();
  await panel.waitFor({ state: "visible" });
  await panel.locator(`[id="command.app.gis.${editorId}.${command}"], [id="command-app.gis.${editorId}.${command}-execute"]`).first().waitFor({ state: "visible" });
}

export async function verifyViewerCommands({ page, shell, appId, editorId, mutations }) {
  const chip = shell.locator(`[data-role="viewer"][data-app-id="${appId}"]:visible`).first();
  await shell.locator(`[data-role="viewer"][data-app-id="${appId}"]`).waitFor({ state: "visible", timeout: 90_000 });
  assert.equal(await chip.getAttribute("data-app-id"), appId, "Command scope must belong to the focused Viewer");
  const root = shell.locator('[data-tab-id="framework.category.command"]:visible').first();
  await root.waitFor({ state: "visible" });
  const tabs = shell.locator('[data-tab-id^="command.category."]:visible');
  if (await tabs.count() === 0) await root.click();
  await tabs.first().waitFor({ state: "visible" });
  const count = await tabs.count();
  assert(count > 0, "Command dock must expose category tabs");
  const categories = [];
  for (let i = 0; i < count; i++) categories.push(await tabs.nth(i).getAttribute("data-tab-id"));
  for (const id of categories) {
    const tab = shell.locator(`[data-tab-id="${id}"]:visible`).first();
    const panel = shell.locator('[data-slot="panel"][data-anchor="bottom-middle"][data-panel-visible="true"]:visible');
    if (await tab.getAttribute("aria-pressed") !== "true" && await tab.getAttribute("aria-selected") !== "true" || await panel.count() === 0) await tab.click();
    await shell.locator(`[data-tab-id="${id}"][aria-pressed="true"]:visible, [data-tab-id="${id}"][aria-selected="true"]:visible`).first().waitFor({ state: "visible" });
    await panel.waitFor({ state: "visible" });
    await shell.locator(`[data-slot="panel"][data-anchor="bottom-middle"][data-panel-visible="true"][data-active-tab-id="${id}"]:visible`).locator('[data-slot="panel-body-stack"]').waitFor({ state: "visible" });
    assert.equal(await chip.getAttribute("data-app-id"), appId, "Viewer must remain focused while checking Command");
    const ids = await panel.locator("[id]").evaluateAll(elements => elements.map(element => element.id));
    const editor = `app.gis.${editorId}.`;
    assert(!ids.some(value => value.startsWith(`command.${editor}`) || value.startsWith(`command-${editor}`)), `Editor command leaked into Viewer Command category ${id}`);
    const viewer = `app.gis.${appId}.`;
    for (const mutation of mutations) {
      const prefix = viewer + mutation;
      assert(!ids.some(value => value === `command.${prefix}` || value.startsWith(`command.${prefix}.arg.`) || value.startsWith(`command-${prefix}-`)), `Viewer mutation ${mutation} exposed in Command category ${id}`);
    }
  }
  return categories;
}
