import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import fixture from "./raster-settled-tools-fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; menu(page: Page, group: string, label: string): Promise<void>; waitForImport(page: Page, existing: string[]): Promise<void> };
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000;

/** 🖌️ Verifies settled pointer tools and their exact image history. */
export async function verifyRasterSettledToolsPage(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const keys = async (): Promise<string[]> => (JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).flatMap(row => row.imageKey ? [row.imageKey] : []);
  const input = Buffer.alloc(fixture.width * fixture.height * 4);
  for (let y = 0; y < fixture.height; y++) for (let x = 0; x < fixture.width; x++) input.set([(x * 7 + y * 3) & 255, (x ^ y) & 255, ((x * y) >> 4) & 255, 255], (y * fixture.width + x) * 4);
  const png = await sharp(input, { raw: { width: fixture.width, height: fixture.height, channels: 4 } }).png().toBuffer();
  const prior = await keys();
  const result = await page.evaluate(async base64 => { const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0)); const h = (window as any).__h; return await h.pick("Import Image") === "ok" ? h.give(new Blob([bytes], { type: "image/png" }), "settled-tools.png") : "picker failed"; }, png.toString("base64"));
  assert.match(String(result), /^fed settled-tools\.png /u);
  await gate.waitForImport(page, prior);
  const imported = await artifactLayer(page, "Imported Image");
  await imported.row.press("Enter");
  await imported.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  await imported.panel.click();
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  let before = await gate.exportPixels(page);
  assert.deepEqual([before.info.width, before.info.height, before.info.channels], [...fixture.canvas, 4]);
  const decoded = await sharp(png).ensureAlpha().raw().toBuffer();
  assert.ok(decoded.equals(input), "Sharp must independently decode the fixture exactly");
  const expected = Buffer.alloc(before.data.length);
  const left = (before.info.width - fixture.width) / 2, top = (before.info.height - fixture.height) / 2;
  for (let y = 0; y < fixture.height; y++) decoded.copy(expected, ((top + y) * before.info.width + left) * 4, y * fixture.width * 4, (y + 1) * fixture.width * 4);
  assert.ok(before.data.equals(expected), "Imported pixels must match the independent PNG decode");
  for (const tool of fixture.tools) {
    await editor.focus();
    await page.keyboard.press(tool.key);
    await surface.and(page.locator(`[data-scene-utility="${tool.utility}"]:not([data-tool-transition])`)).waitFor({ timeout });
    const oldKeys = await keys();
    const box = await surface.locator("canvas").first().boundingBox();
    assert.ok(box && box.width > 40 && box.height > 40);
    const x = box.x + box.width * tool.position[0]!, y = box.y + box.height * tool.position[1]!;
    assert.ok(await editor.evaluate((element, point) => element.contains(document.elementFromPoint(point.x, point.y)), { x, y }));
    await page.mouse.move(x - fixture.strokeRadius, y - fixture.strokeRadius);
    await page.mouse.down();
    await page.mouse.move(x + fixture.strokeRadius, y + fixture.strokeRadius, { steps: fixture.steps });
    await page.mouse.up();
    await gate.waitForImport(page, oldKeys);
    const after = await gate.exportPixels(page);
    assert.deepEqual(after.info, before.info);
    assert.ok(!after.data.equals(before.data), `${tool.utility} must change pixels`);
    let less = 0;
    for (let i = 3; i < after.data.length; i += 4) if (after.data[i]! < before.data[i]!) less++;
    if (tool.effect === "erase") assert.ok(less > 0, "Eraser must reduce alpha");
    else assert.equal(less, 0, `${tool.utility} must not erase`);
    const afterKeys = await keys();
    await gate.menu(page, "Edit", "Undo");
    await gate.waitForImport(page, afterKeys);
    assert.ok((await gate.exportPixels(page)).data.equals(before.data), `${tool.utility} Undo must restore exact pixels`);
    const undoKeys = await keys();
    await gate.menu(page, "Edit", "Redo");
    await gate.waitForImport(page, undoKeys);
    assert.ok((await gate.exportPixels(page)).data.equals(after.data), `${tool.utility} Redo must restore exact pixels`);
    before = after;
  }
}
