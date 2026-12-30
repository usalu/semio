/** 🛬️ Exercises an external-file drop through Chromium's native drag input. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-file-drop.json" with { type: "json" };
import { offerPictureFixtureV1, patternImage, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";
import { waitForCanvasColor } from "../🔬️raster-check-driver.ts";

type DropGate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<{ data: Buffer; info: { width: number; height: number; channels: number } }>;
  menu(page: Page, group: string, label: string): Promise<void>;
};

const composite = '[data-surface-id$=":raster-composite"]';
const limit = 60_000;

async function expectPicture(page: Page, count: number) {
  const witness = await page.waitForFunction(([selector, expected]) => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "null") as { imageKey?: string }[] | null;
    return layers !== null && layers.filter(layer => !!layer.imageKey).length === expected;
  }, [composite, count] as const, { polling: 250, timeout: limit });
  await witness.dispose();
}

export async function verifyRasterFileDropPage(page: Page, gate: DropGate): Promise<void> {
  await gate.emptyExample(page);
  const backdrop = await sharp({ create: { width: fixture.backdrop.width, height: fixture.backdrop.height, channels: 4, background: fixture.backdrop.color } }).png().toBuffer();
  assert.match(await offerPictureFixtureV1(page, "drop-backdrop.png", "image/png", backdrop), /^fed drop-backdrop[.]png /u);
  await expectPicture(page, 1);
  await releasePictureFixturesV1(page);
  const previous = await gate.exportPixels(page);
  const scene = page.locator(composite).first();
  const canvas = scene.locator("canvas").first();
  const editorWindow = scene.locator('xpath=ancestor::*[@data-slot="window"][1]');
  const owner = await editorWindow.getAttribute("id");
  assert.ok(owner, "The canvas must belong to a window");
  const box = await canvas.boundingBox();
  assert.ok(box);
  const { width, height, filename } = fixture;
  const color: readonly [number, number, number] = [fixture.backdrop.color.r, fixture.backdrop.color.g, fixture.backdrop.color.b];
  const point = await waitForCanvasColor(scene, color);
  const png = await patternImage(width, height, "png");
  const expected = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
  await mkdir(generated, { recursive: true });
  const scratch = await mkdtemp(join(generated, "drop-"));
  const cdp = await page.context().newCDPSession(page);
  const data = { items: [], files: [join(scratch, filename)], dragOperationsMask: 1 };
  const x = box.x + box.width * point.x;
  const y = box.y + box.height * point.y;
  try {
    await writeFile(data.files[0]!, png);
    await cdp.send("Input.dispatchDragEvent", { type: "dragEnter", x, y, data });
    await cdp.send("Input.dispatchDragEvent", { type: "dragOver", x, y, data });
    await editorWindow.and(page.locator("[data-file-drop-target]")).waitFor({ timeout: limit });
    await cdp.send("Input.dispatchDragEvent", { type: "drop", x, y, data });
    await editorWindow.and(page.locator("[data-file-drop-target]")).waitFor({ state: "hidden", timeout: limit });
    await expectPicture(page, 2);
    assert.equal(await editorWindow.getAttribute("id"), owner, "A canvas drop must stay in the current drawing");
    const placed = await gate.exportPixels(page);
    assert.deepEqual(placed.info, previous.info);
    assert.equal(placed.info.channels, 4);
    const changed: { x: number; y: number }[] = [];
    for (let index = 0; index < placed.data.length; index += 4) {
      if (!placed.data.subarray(index, index + 4).equals(previous.data.subarray(index, index + 4))) {
        const sample = index / 4;
        changed.push({ x: sample % placed.info.width, y: Math.floor(sample / placed.info.width) });
      }
    }
    assert.equal(changed.length, width * height, "Only the dropped pixels should change");
    const left = Math.min(...changed.map(pixel => pixel.x));
    const top = Math.min(...changed.map(pixel => pixel.y));
    const visible = await sharp(placed.data, { raw: { width: placed.info.width, height: placed.info.height, channels: 4 } })
      .extract({ left, top, width, height }).raw().toBuffer({ resolveWithObject: true });
    assert.ok(visible.data.equals(expected.data), "The dropped picture must match every source pixel");
    console.log("Passed native file drag feedback and pixel-exact drop");

    await gate.menu(page, "Edit", "Undo");
    await expectPicture(page, 1);
    const undone = await gate.exportPixels(page);
    assert.deepEqual(undone.info, previous.info);
    assert.ok(undone.data.equals(previous.data), "Undo must restore the pre-drop drawing");
    await gate.menu(page, "Edit", "Redo");
    await expectPicture(page, 2);
    const redone = await gate.exportPixels(page);
    assert.deepEqual(redone.info, placed.info);
    assert.ok(redone.data.equals(placed.data), "Redo must restore every dropped pixel");
    console.log("Passed Undo and exact Redo of the dropped picture");
  } finally {
    await cdp.detach().catch(() => undefined);
    await rm(scratch, { recursive: true, force: true });
  }
}
