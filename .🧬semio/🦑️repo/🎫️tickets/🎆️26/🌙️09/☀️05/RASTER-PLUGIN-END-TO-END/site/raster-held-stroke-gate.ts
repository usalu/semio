import assert from "node:assert/strict";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import fixture from "./raster-held-stroke.fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
type History = { cursor: number; entries: number; canUndo: boolean; canRedo: boolean; undoLabel: string | null; redoLabel: string | null };
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** ✍️ Verifies that keyboard history waits for a real held pointer stroke and replays its exact pixels. */
export async function verifyRasterHeldStroke(page: Page, gate: Gate): Promise<void> {
  const surface = page.locator(composite).first();
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  const history = page.locator("[data-history-json]").filter({ visible: true }).first();
  const keys = async (): Promise<string[]> => (JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).flatMap(row => row.imageKey ? [row.imageKey] : []);
  const historyValue = async (): Promise<History> => JSON.parse(await history.getAttribute("data-history-json") ?? "null");
  const stroke = async (position: number, heldUndo = false) => {
    const box = await surface.locator("canvas").first().boundingBox();
    assert.ok(box && box.width > 40 && box.height > 40, "The canvas must be visible");
    const center = { x: box.x + box.width * position, y: box.y + box.height * position };
    const start = { x: center.x - fixture.radius, y: center.y - fixture.radius };
    assert.ok(await editor.evaluate((element, point) => element.contains(document.elementFromPoint(point.x, point.y)), start), "The stroke must reach the image editor");
    await editor.focus();
    await page.mouse.move(start.x, start.y);
    await page.mouse.down();
    try {
      await page.mouse.move(center.x + fixture.radius, center.y + fixture.radius, { steps: fixture.steps });
      if (heldUndo) await page.keyboard.press(fixture.undo);
    } finally { await page.mouse.up(); }
  };
  const prepare = async () => {
    await gate.emptyExample(page);
    const initial = await keys();
    assert.match(String(await page.evaluate(size => (window as any).__h.importImage(size, size, "image/png"), fixture.image)), /^fed p128x128\.png /u);
    await gate.waitForImport(page, initial);
    const imported = await artifactLayer(page, "Imported Image");
    await imported.row.press("Enter");
    await imported.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
    await imported.panel.click();
    await editor.focus();
    await page.keyboard.press("b");
    await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({ timeout });
    const blank = await gate.exportPixels(page);
    const before = await keys();
    await stroke(fixture.firstPosition);
    await gate.waitForImport(page, before);
    const first = await gate.exportPixels(page);
    assert.deepEqual(first.info, blank.info);
    assert.equal(first.info.channels, 4);
    assert.ok(!first.data.equals(blank.data), "The first, distinct stroke must change pixels");
    return first;
  };

  const firstReference = await prepare();
  const referenceKeys = await keys();
  await stroke(fixture.secondPosition);
  await gate.waitForImport(page, referenceKeys);
  const expected = await gate.exportPixels(page);
  assert.deepEqual(expected.info, firstReference.info);
  assert.ok(!expected.data.equals(firstReference.data), "The second stroke must change the reference image");

  const first = await prepare();
  assert.deepEqual(first.info, firstReference.info);
  assert.ok(first.data.equals(firstReference.data), "The fresh reference and test documents must have identical first strokes");
  await (await page.waitForFunction(() => {
    const node = [...document.querySelectorAll("[data-history-json]")].find(element => element.getClientRects().length > 0);
    const value = JSON.parse(node?.getAttribute("data-history-json") ?? "null");
    return value?.canUndo === true && value.canRedo === false && value.undoLabel === "Paint Stroke";
  }, undefined, { polling: 250, timeout })).dispose();
  const before = await historyValue();
  assert.ok(before?.canUndo && !before.canRedo && Number.isSafeInteger(before.cursor), "The first stroke must be the current history tip");
  const trace = await page.evaluateHandle(() => {
    const rows: { type: string; key?: string; trusted: boolean; down: boolean; target?: string }[] = [];
    let down = false;
    const record = (event: Event) => {
      if (event.type === "pointerdown") down = true;
      if (event.type === "pointerup" || event.type === "pointercancel") down = false;
      const key = event instanceof KeyboardEvent ? event.key : undefined;
      if ((key && key.toLowerCase() !== "z") || rows.length >= 24) return;
      rows.push({ type: event.type, key, trusted: event.isTrusted, down, target: event.target instanceof Element ? event.target.closest("[data-pixel-editing]")?.getAttribute("role") ?? undefined : undefined });
    };
    for (const type of ["pointerdown", "pointerup", "pointercancel", "keydown"]) document.addEventListener(type, record, true);
    return { rows, stop: () => { for (const type of ["pointerdown", "pointerup", "pointercancel", "keydown"]) document.removeEventListener(type, record, true); } };
  });
  try {
    await stroke(fixture.secondPosition, true);
    const events = await trace.evaluate(value => value.rows);
    assert.ok(events.some(row => row.type === "pointerdown" && row.trusted && row.target === "application"), "A trusted pointer press must reach the image editor");
    assert.ok(events.some(row => row.type === "keydown" && row.key?.toLowerCase() === "z" && row.trusted && row.down && row.target === "application"), "Undo must be pressed while that pointer remains held");
    assert.ok(events.some(row => row.type === "pointerup" && row.trusted), "The pointer must be released");
    await (await page.waitForFunction(({ cursor }) => {
      const node = [...document.querySelectorAll("[data-history-json]")].find(element => element.getClientRects().length > 0);
      if (!node) return false;
      const value = JSON.parse(node.getAttribute("data-history-json") ?? "null");
      return value?.cursor === cursor && value.canRedo === true && value.redoLabel === "Paint Stroke";
    }, { cursor: before.cursor }, { polling: 250, timeout })).dispose();
    const undone = await gate.exportPixels(page);
    assert.deepEqual(undone.info, first.info);
    assert.ok(undone.data.equals(first.data), "Held-stroke Undo must preserve the exact first stroke and remove the second");
    const undoneKeys = await keys();
    await editor.focus();
    await page.keyboard.press(fixture.redo);
    await gate.waitForImport(page, undoneKeys);
    const redone = await gate.exportPixels(page);
    assert.deepEqual(redone.info, expected.info);
    assert.ok(redone.data.equals(expected.data), "Redo must restore the exact independently drawn second stroke");
  } catch (error) {
    console.log("Held-stroke diagnostic", { events: await trace.evaluate(value => value.rows).catch(() => []), history: await historyValue().catch(() => null), keys: await keys().catch(() => []), notices: await page.locator("[data-notice-code],[role=alert]").allTextContents().catch(() => []) });
    throw error;
  } finally { await trace.evaluate(value => value.stop()).catch(() => {}); await trace.dispose(); }
  console.log("Passed held-pointer keyboard Undo and pixel-exact Redo");
}
