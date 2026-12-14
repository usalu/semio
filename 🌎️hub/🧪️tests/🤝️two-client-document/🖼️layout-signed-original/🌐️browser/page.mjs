/** 📖️ Creates and selects published Layout pages through the real Blueprint window. */
import assert from "node:assert/strict";
import { waitForProjection } from "./projection.mjs";

const id = value => "[id=" + JSON.stringify(value) + "]";
const pagePrefix = "panel:framework.panel.artifact/layout-document.page.";
const windowSegment = windowId => windowId.split(/[-_ .]+/).filter(Boolean).map((part, i) => i ? part[0].toUpperCase() + part.slice(1) : part[0].toLowerCase() + part.slice(1)).join("");

export async function publishedPageIds(panel) {
  return panel.locator("[role=treeitem][id]").evaluateAll((rows, prefix) => rows.map(row => row.id).filter(value => value.startsWith(prefix)).map(value => value.slice(prefix.length)), pagePrefix);
}

export async function createBlueprintPage(page, windowId, before, readPages) {
  const engagement = "framework.window." + windowSegment(windowId) + ".engagement";
  const pane = page.locator(id(engagement) + " [data-slot=window-action-pane]:visible");
  if (!await pane.count()) await page.locator(id(engagement + ".toggle") + ":visible").click();
  const execute = pane.locator('[id$=".action.addPage.execute"]:visible');
  if (!await execute.count()) await pane.locator(id("action.addPage") + ":visible").click();
  if (await execute.count()) await execute.press("Enter");
  const added = await waitForProjection("new Blueprint page", async () => (await readPages()).filter(value => !before.includes(value)), value => value.length === 1, { pause: ms => page.waitForTimeout(ms), timeout: 90000, interval: 200 });
  return added[0];
}

export async function selectBlueprintPage(page, windowId, pageId) {
  const control = windowId + "/page";
  const option = page.locator(id(control) + "[role=combobox]:visible");
  if (!await option.count()) await page.locator(id("framework.window." + windowSegment(windowId) + ".measures.unfold") + ":visible").click();
  if (await option.getAttribute("data-published-value") !== pageId) {
    await option.click();
    const controls = await option.getAttribute("aria-controls");
    assert.ok(controls, "Page listbox identity");
    await page.locator(id(controls) + " [role=option][data-value=" + JSON.stringify(pageId) + "]:visible").click();
  }
  await page.waitForFunction(([key, value]) => document.getElementById(key)?.getAttribute("data-published-value") === value, [control, pageId], { timeout: 45000 });
}
