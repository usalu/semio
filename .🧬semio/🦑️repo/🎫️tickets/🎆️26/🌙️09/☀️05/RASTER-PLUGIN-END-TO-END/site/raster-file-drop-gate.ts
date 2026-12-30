/** 🛬️ Exercises an external-file drop through Chromium's native drag input. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { CDPSession, JSHandle, Page } from "playwright";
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

/** 🧲️ Verifies native drop or the explicit browser picture MIME alias. */
export async function verifyRasterFileDropPage(page: Page, gate: DropGate, useMimeAlias = false): Promise<void> {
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
  const x = box.x + box.width * point.x;
  const y = box.y + box.height * point.y;
  let scratch: string | undefined;
  let cdp: CDPSession | undefined;
  let transfer: JSHandle<DataTransfer> | undefined;
  try {
    if (useMimeAlias) {
      transfer = await page.evaluateHandle(({ base64, filename, type }) => {
        const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
        const data = new DataTransfer();
        data.items.add(new File([bytes], filename, { type }));
        if (data.files[0]?.type !== type) throw Error("The browser discarded the fixture MIME alias");
        return data;
      }, { base64: png.toString("base64"), filename, type: fixture.alternateMime });
    } else {
      await mkdir(generated, { recursive: true });
      scratch = await mkdtemp(join(generated, "drop-"));
      await writeFile(join(scratch, filename), png);
      cdp = await page.context().newCDPSession(page);
    }
    const dispatch = async (type: "dragEnter" | "dragOver" | "drop") => {
      if (cdp && scratch) {
        const data = { items: [], files: [join(scratch, filename)], dragOperationsMask: 1 };
        await cdp.send("Input.dispatchDragEvent", { type, x, y, data });
        return;
      }
      assert.ok(transfer);
      await page.evaluate(({ x, y, type, transfer }) => {
        const target = document.elementFromPoint(x, y);
        if (!target || !(transfer instanceof DataTransfer)) throw Error("Missing browser file drop target");
        target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: transfer }));
      }, { x, y, type: type.toLowerCase(), transfer });
    };
    await dispatch("dragEnter");
    await dispatch("dragOver");
    await editorWindow.and(page.locator("[data-file-drop-target]")).waitFor({ timeout: limit });
    await dispatch("drop");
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
    console.log(useMimeAlias ? "Passed pixel-exact drop with the browser MIME alias" : "Passed native file drag feedback and pixel-exact drop");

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
    await transfer?.dispose();
    await cdp?.detach().catch(() => undefined);
    if (scratch) await rm(scratch, { recursive: true, force: true });
  }
}
