import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";
import fixture from "./raster-keyboard-selection.fixture.json" with { type: "json" };

/** ⌨️ Reaches a visible host control through the normal Tab sequence. */
async function tabTo(page: Page, target: Locator): Promise<void> {
  await target.waitFor({ state: "visible", timeout: 30000 });
  for (let index = 0; index < 250; index++) {
    if (await target.evaluate(element => document.activeElement === element)) return;
    await page.keyboard.press("Tab");
  }
  throw new Error("Control was not reachable through Tab: " + await target.getAttribute("id"));
}

/** 🧭️ Enters the tree by Tab and moves to its layer using the tree's arrow navigation. */
async function navigateToRow(page: Page, tree: Locator, row: Locator): Promise<void> {
  const stop = tree.locator('[role="treeitem"][tabindex="0"]').first();
  await tabTo(page, stop);
  for (let index = 0; index < 100; index++) {
    if (await row.evaluate(element => document.activeElement === element)) return;
    await page.keyboard.press("ArrowDown");
  }
  throw new Error("Layer row was not reachable through tree navigation");
}

/** 🌳️ Checks both modifier-space paths on a mounted, single-layer Raster example. */
export async function verifyRasterKeyboardSelection(page: Page): Promise<void> {
  const picker = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).first();
  await picker.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: fixture.example, exact: true }).click();
  const documentTab = page.getByRole("button", { name: "Document", exact: true }).filter({ visible: true }).first();
  await tabTo(page, documentTab);
  if (await documentTab.getAttribute("aria-pressed") !== "true") await page.keyboard.press("Enter");
  const row = page.getByRole("treeitem", { name: new RegExp("^" + fixture.layer + "(?:\\b|$)") }).filter({ visible: true }).first();
  await row.waitFor({ state: "visible", timeout: 30000 });
  const tree = row.locator('xpath=ancestor::*[@role="tree" and @aria-multiselectable="true"][1]');
  assert.equal(await tree.count(), 1, "Layer row belongs to a multiple-selection ARIA tree");
  for (const modifier of fixture.modifiers) {
    await navigateToRow(page, tree, row);
    if (await row.getAttribute("aria-selected") !== "true") await page.keyboard.press("Space");
    await row.and(page.locator('[aria-selected="true"]')).waitFor({ state: "visible", timeout: 30000 });
    await navigateToRow(page, tree, row);
    await page.keyboard.press(modifier + "+Space");
    await row.and(page.locator('[aria-selected="false"]')).waitFor({ state: "visible", timeout: 30000 });
    const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
    await tabTo(page, inspection);
    if (await inspection.getAttribute("aria-pressed") !== "true") await page.keyboard.press("Enter");
    for (const name of fixture.documentSections) await page.getByText(name, { exact: true }).filter({ visible: true }).first().waitFor({ state: "visible", timeout: 30000 });
    await tabTo(page, documentTab);
    if (await documentTab.getAttribute("aria-pressed") !== "true") await page.keyboard.press("Enter");
  }
}
