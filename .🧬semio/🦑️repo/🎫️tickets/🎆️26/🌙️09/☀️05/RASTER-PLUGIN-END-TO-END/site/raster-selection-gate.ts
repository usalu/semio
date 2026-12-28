import assert from "node:assert/strict";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000;

/** 🧮️ The exact 9 by 7 region selected by the keyboard from the centre of the 128-pixel fixture. */
export function clearedSelection(before: Buffer, width: number, height: number): Buffer {
  assert.equal(width, 512); assert.equal(height, 512); assert.equal(before.length, width * height * 4);
  const expected = Buffer.from(before);
  for (let y = 256; y < 263; y++) for (let x = 256; x < 265; x++) expected.fill(0, (y * width + x) * 4, (y * width + x + 1) * 4);
  return expected;
}

async function openSelectedPicture(page: Page, gate: Gate) {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const layers = async (): Promise<{ id: string; name: string; imageKey?: string }[]> =>
    JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]");
  const keys = async (): Promise<string[]> => (await layers()).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const initial = await keys();
  assert.match(String(await page.evaluate('window.__h.importImage(128, 128, "image/png")')), /^fed p128x128\.png /u);
  await gate.waitForImport(page, initial);
  const imported = await artifactLayer(page, "Imported Image");
  await imported.row.press("Enter");
  await imported.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  await imported.panel.click();
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  return { surface, editor, keys, layers };
}

/** 🔲️ Selects a rectangle with real keyboard input and checks deletion and history with Sharp-decoded exports. */
export async function verifyRasterSelection(page: Page, gate: Gate): Promise<void> {
  const { surface, editor, keys } = await openSelectedPicture(page, gate);
  await editor.focus();
  await page.keyboard.press("m");
  await surface.and(page.locator('[data-scene-utility="selectMarquee"]:not([data-tool-transition])')).waitFor({ timeout });
  const before = await gate.exportPixels(page);
  assert.equal(before.info.channels, 4);
  const expected = clearedSelection(before.data, before.info.width, before.info.height);
  assert.ok(!expected.equals(before.data), "The selected region must contain pixels");
  await editor.focus();
  for (let i = 0; i < 8; i++) await page.keyboard.press("Shift+ArrowRight");
  for (let i = 0; i < 6; i++) await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Enter");
  await editor.and(page.locator('[data-pixel-selection="ready"]')).waitFor({ timeout });
  const oldKeys = await keys();
  await editor.focus();
  await page.keyboard.press("Delete");
  await gate.waitForImport(page, oldKeys);
  const after = await gate.exportPixels(page);
  assert.deepEqual(after.info, before.info);
  assert.ok(after.data.equals(expected), "Delete must clear exactly the selected rectangle");
  const deletedKeys = await keys();
  await editor.focus();
  await page.keyboard.press("ControlOrMeta+z");
  await gate.waitForImport(page, deletedKeys);
  assert.ok((await gate.exportPixels(page)).data.equals(before.data), "Keyboard Undo must restore every pixel");
  await editor.focus();
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await gate.waitForImport(page, oldKeys);
  assert.ok((await gate.exportPixels(page)).data.equals(expected), "Keyboard Redo must restore the exact cleared rectangle");
  console.log("Passed rectangle selection, Delete and pixel-exact Undo/Redo.");
}

/** 🗑️ Without a pixel selection, Delete removes the selected layer and Undo restores its rendered pixels. */
export async function verifyRasterLayerDelete(page: Page, gate: Gate): Promise<void> {
  const { editor, keys, layers } = await openSelectedPicture(page, gate);
  const before = await gate.exportPixels(page);
  const original = await layers();
  const imported = original.find(layer => layer.name === "Imported Image");
  assert.ok(imported?.id && imported.imageKey, "The selected import must be a painted layer");
  await editor.focus();
  await editor.and(page.locator('[data-pixel-selection="ready"]')).waitFor({ state: "hidden", timeout });
  await page.keyboard.press("Delete");
  const witness = await page.waitForFunction(({ selector, id }) => {
    const json = document.querySelector(selector)?.getAttribute("data-layers-json");
    return json !== null && json !== undefined && !(JSON.parse(json) as { id: string }[]).some(layer => layer.id === id);
  }, { selector: composite, id: imported.id }, { timeout });
  await witness.dispose();
  assert.deepEqual((await layers()).map(layer => layer.id), original.filter(layer => layer.id !== imported.id).map(layer => layer.id));
  const remaining = await keys();
  await editor.focus();
  await page.keyboard.press("ControlOrMeta+z");
  await gate.waitForImport(page, remaining);
  const restored = await gate.exportPixels(page);
  assert.deepEqual(restored.info, before.info);
  assert.deepEqual(restored.data, before.data);
}
