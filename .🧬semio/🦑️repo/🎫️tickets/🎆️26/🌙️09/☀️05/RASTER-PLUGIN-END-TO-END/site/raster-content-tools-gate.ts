import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import { offerPictureFixtureV1, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";
import fixture from "./raster-content-tools.json" with { type: "json" };

type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Readonly<{ data: Buffer; info: { width: number; height: number; channels: number } }>>;
  menu(page: Page, group: string, label: string): Promise<void>;
};

const composite = '[data-surface-id$=":raster-composite"]';
const limit = 60_000;

/** 🪟️ Observes the actual number of layers in the composite scene. */
async function layers(page: Page, count: number) {
  const witness = await page.waitForFunction(([selector, expected]) => JSON.parse(document.querySelector(selector as string)?.getAttribute("data-layers-json") ?? "[]").length === expected, [composite, count], { polling: 250, timeout: limit });
  await witness.dispose();
}

/** 🎨️ Requires real Shape and Text pixels and exact Undo. */
export async function verifyRasterContentToolsPage(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const png = await sharp({ create: { width: fixture.base.width, height: fixture.base.height, channels: 4, background: fixture.base.color } }).png().toBuffer();
  assert.match(await offerPictureFixtureV1(page, "content-base.png", "image/png", png), /^fed content-base[.]png /u);
  await layers(page, 2);
  await releasePictureFixturesV1(page);
  const baseline = await gate.exportPixels(page);
  const editor = page.locator(composite).first();
  const select = async (tool: { key: string; utility: string }, content: string) => {
    const canvasInput = editor.getByRole("application", { name: "Image editor", exact: true })
      .or(editor.locator("[data-content-tool]")).filter({ visible: true }).first();
    await canvasInput.focus();
    await page.keyboard.press(tool.key);
    await editor.and(page.locator(`[data-scene-utility="${tool.utility}"]:not([data-tool-transition])`)).waitFor({ timeout: limit });
    return editor.locator(`[data-content-tool="${content}"]`).filter({ visible: true }).first();
  };
  const position = async (fraction: number[]) => {
    const box = await editor.locator("canvas").first().boundingBox();
    assert.ok(box && box.width > 40 && box.height > 40);
    return { x: box.x + box.width * fraction[0]!, y: box.y + box.height * fraction[1]! };
  };
  const hit = async (overlay: Awaited<ReturnType<typeof select>>, point: { x: number; y: number }) => {
    assert.ok(await overlay.evaluate((element, p) => element.contains(document.elementFromPoint(p.x, p.y)), point), "The content tool must receive the pointer");
  };

  const shape = await select(fixture.shape, "shape");
  const from = await position(fixture.shape.from), to = await position(fixture.shape.to);
  await hit(shape, from);
  await hit(shape, to);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps: fixture.shape.steps });
  await shape.locator("svg path").waitFor({ state: "attached", timeout: limit });
  await page.mouse.up();
  await layers(page, 3);
  const shaped = await gate.exportPixels(page);
  assert.deepEqual(shaped.info, baseline.info);
  assert.ok(!shaped.data.equals(baseline.data), "Shape commitment must change exported pixels");
  console.log("Passed Shape live outline and exported pixels");

  const text = await select(fixture.text, "text");
  const at = await position(fixture.text.at);
  await hit(text, at);
  await page.mouse.click(at.x, at.y);
  const field = editor.locator("textarea[data-canvas-text-editor]").filter({ visible: true }).first();
  await field.waitFor({ timeout: limit });
  await field.fill(fixture.text.value);
  await field.press("Control+Enter");
  await field.waitFor({ state: "hidden", timeout: limit });
  await layers(page, 4);
  const written = await gate.exportPixels(page);
  assert.deepEqual(written.info, shaped.info);
  assert.ok(!written.data.equals(shaped.data), "Text commitment must change exported pixels");
  console.log("Passed on-canvas Text editing and exported glyphs");

  for (const [count, expected] of [[3, shaped.data], [2, baseline.data]] as const) {
    await gate.menu(page, "Edit", "Undo");
    await layers(page, count);
    assert.ok((await gate.exportPixels(page)).data.equals(expected), "Undo must restore exact exported pixels");
  }
  console.log("Passed exact undo of Text and Shape");
}
