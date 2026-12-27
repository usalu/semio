import assert from "node:assert/strict";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  menu(page: Page, group: string, label: string): Promise<void>;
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

/** 🔲️ Selects a rectangle with real keyboard input and checks deletion and history with Sharp-decoded exports. */
export async function verifyRasterSelection(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const keys = async (): Promise<string[]> => {
    const layers = JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
    return layers.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  };
  const initial = await keys();
  assert.match(String(await page.evaluate('window.__h.importImage(128, 128, "image/png")')), /^fed p128x128\.png /u);
  await gate.waitForImport(page, initial);
  const imported = await artifactLayer(page, "Imported Image");
  await imported.row.press("Enter");
  await imported.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  await imported.panel.click();
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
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
  await page.getByRole("status").filter({ hasText: /^Edit (applied|submitted)$/u }).first().waitFor({ timeout });
  const oldKeys = await keys();
  await editor.focus();
  await page.keyboard.press("Delete");
  await gate.waitForImport(page, oldKeys);
  const after = await gate.exportPixels(page);
  assert.deepEqual(after.info, before.info);
  assert.ok(after.data.equals(expected), "Delete must clear exactly the selected rectangle");
  const deletedKeys = await keys();
  await gate.menu(page, "Edit", "Undo");
  await gate.waitForImport(page, deletedKeys);
  assert.ok((await gate.exportPixels(page)).data.equals(before.data), "Undo must restore every pixel");
  await gate.menu(page, "Edit", "Redo");
  await gate.waitForImport(page, oldKeys);
  assert.ok((await gate.exportPixels(page)).data.equals(expected), "Redo must restore the exact cleared rectangle");
  console.log("Passed rectangle selection, Delete and pixel-exact Undo/Redo.");
}
