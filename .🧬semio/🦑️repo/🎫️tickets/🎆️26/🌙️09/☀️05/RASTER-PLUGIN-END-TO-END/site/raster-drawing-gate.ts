import assert from "node:assert/strict";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type DrawingGate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  menu(page: Page, group: string, label: string): Promise<void>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 🖌️ Checks drawing and exact history, optionally including the rapid tool transition. */
export async function verifyRasterDrawing(page: Page, gate: DrawingGate, key: "Enter" | "Space", mode: "rapid" | "settled" = "rapid"): Promise<void> {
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
  const settled = async (tool: string) => {
    await surface.and(page.locator('[data-scene-utility="' + tool + '"]:not([data-tool-transition])')).waitFor({ timeout });
  };
  let afterImmediate: Pixels;
  let observed: { tool: string | null; pending: boolean; editor: boolean } | undefined;
  if (mode === "rapid") {
    await page.keyboard.press("e");
    await settled("paintEraser");
    const before = await gate.exportPixels(page);
    assert.equal(before.info.channels, 4);
    const oldKeys = await keys();
    await editor.focus();
    await page.evaluate(({ selector, key }) => {
      const listener = (event: KeyboardEvent) => {
        if (event.key !== (key === "Space" ? " " : key)) return;
        const surface = document.querySelector(selector);
        (window as any).__rasterDrawingTransition = { tool: surface?.getAttribute("data-scene-utility"), pending: surface?.hasAttribute("data-tool-transition"), editor: event.target instanceof HTMLElement && event.target.hasAttribute("data-pixel-editing") };
        document.removeEventListener("keydown", listener, true);
      };
      document.addEventListener("keydown", listener, true);
    }, { selector: composite, key });
    await page.keyboard.press("b");
    await page.keyboard.press(key);
    await page.waitForFunction(() => (window as any).__rasterDrawingTransition, undefined, { timeout });
    observed = await page.evaluate(() => (window as any).__rasterDrawingTransition as { tool: string | null; pending: boolean; editor: boolean } | undefined);
    assert.ok(observed?.editor, "The immediate key must target the image editor");
    await settled("paintBrush");
    const accepted = observed.tool === "paintBrush" && !observed.pending;
    if (accepted) await gate.waitForImport(page, oldKeys);
    afterImmediate = await gate.exportPixels(page);
    assert.deepEqual(afterImmediate.info, before.info);
    if (!accepted) assert.ok(afterImmediate.data.equals(before.data), "A transition key must not paint with the old eraser");
    else assert.ok(!afterImmediate.data.equals(before.data), "An accepted Brush key must paint");
    let erased = 0;
    for (let i = 3; i < before.data.length; i += 4) if (afterImmediate.data[i]! < before.data[i]!) erased++;
    assert.equal(erased, 0, "The immediate key must not erase a pixel");
  } else {
    await page.keyboard.press("b");
    await settled("paintBrush");
    afterImmediate = await gate.exportPixels(page);
    assert.equal(afterImmediate.info.channels, 4);
  }
  await editor.focus();
  for (let i = 0; i < 40; i++) await page.keyboard.press("ArrowRight");
  const keyBefore = await keys();
  await page.keyboard.press(key);
  await gate.waitForImport(page, keyBefore);
  const keyboard = await gate.exportPixels(page);
  assert.ok(!keyboard.data.equals(afterImmediate.data), "The settled keyboard mark must change exported pixels");
  const keyboardKeys = await keys();
  const box = await surface.locator("canvas").first().boundingBox();
  assert.ok(box && box.width > 40 && box.height > 40, "The drawing canvas must be visible");
  const start = { x: box.x + box.width * 0.48, y: box.y + box.height * 0.48 };
  assert.ok(await editor.evaluate((element, point) => element.contains(document.elementFromPoint(point.x, point.y)), start), "The stroke must reach the editor");
  await page.mouse.move(start.x - 6, start.y - 6);
  await page.mouse.down();
  await page.mouse.move(start.x + 6, start.y + 6, { steps: 6 });
  await page.mouse.up();
  await gate.waitForImport(page, keyboardKeys);
  const painted = await gate.exportPixels(page);
  assert.ok(!painted.data.equals(keyboard.data), "The pointer stroke must change exported pixels");
  const paintedKeys = await keys();
  await gate.menu(page, "Edit", "Undo");
  await gate.waitForImport(page, paintedKeys);
  assert.ok((await gate.exportPixels(page)).data.equals(keyboard.data), "Undo must restore the exact keyboard-mark image");
  await gate.menu(page, "Edit", "Redo");
  await gate.waitForImport(page, keyboardKeys);
  assert.ok((await gate.exportPixels(page)).data.equals(painted.data), "Redo must restore the exact pointer-stroke image");
  console.log("Passed " + mode + " " + key + " drawing, pointer stroke and exact Undo/Redo", observed);
}
