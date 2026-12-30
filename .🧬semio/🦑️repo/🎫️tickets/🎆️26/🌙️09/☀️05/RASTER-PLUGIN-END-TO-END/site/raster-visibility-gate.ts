import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-move.fixture.json" with { type: "json" };
import { moveOracle } from "./raster-move-gate.ts";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void>; menu(page: Page, group: string, label: string): Promise<void> };
type Layer = { id: string; imageKey?: string; visible?: boolean };
const composite = "[data-surface-id$=\":raster-composite\"]";
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

async function image(layer: typeof fixture.lower): Promise<Buffer> {
  const [width, height] = layer.size;
  return sharp({ create: { width: width!, height: height!, channels: 4, background: { r: layer.rgba[0]!, g: layer.rgba[1]!, b: layer.rgba[2]!, alpha: 1 } } }).png().toBuffer();
}

/** 🎨️ Independently composites the lower image and, when visible, the upper image. */
export async function visibilityOracle(visible: boolean): Promise<Buffer> {
  if (visible) return moveOracle(0);
  const [width, height] = fixture.canvas, [w, h] = fixture.lower.size;
  return sharp({ create: { width: width!, height: height!, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite([{ input: await image(fixture.lower), left: (width! - w!) / 2, top: (height! - h!) / 2 }]).raw().toBuffer();
}

/** 👁️ Hides the selected upper layer and checks exact pixels, Undo and Redo. */
export async function verifyRasterVisibility(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const stack = async (): Promise<Layer[]> => JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]");
  const keys = async () => (await stack()).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const add = async (layer: typeof fixture.lower): Promise<Layer> => {
    const before = await keys(), bytes = await image(layer);
    const delivered = await page.evaluate(async ({ base64, name }) => {
      const picked = await (window as any).__h.pick("Import Image");
      if (picked !== "ok") return picked;
      const data = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
      return (window as any).__h.give(new Blob([data], { type: "image/png" }), name);
    }, { base64: bytes.toString("base64"), name: layer.name });
    assert.equal(delivered, `fed ${layer.name} ${bytes.length}`);
    await gate.waitForImport(page, before);
    const added = (await stack()).filter(item => item.imageKey && !before.includes(item.imageKey));
    assert.equal(added.length, 1, "Each import must create exactly one layer");
    return added[0]!;
  };
  const lower = await add(fixture.lower), upper = await add(fixture.upper);
  assert.notEqual(lower.id, upper.id);
  const before = await gate.exportPixels(page);
  assert.deepEqual([before.info.width, before.info.height, before.info.channels], [...fixture.canvas, 4]);
  assert.ok(before.data.equals(await visibilityOracle(true)), "Both visible layers must match their independent exact composite");
  const artifact = page.getByRole("tab", { name: "Artifact", exact: true }).or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
  const row = page.locator(`[role="treeitem"][id$=${JSON.stringify(upper.id)}]`).filter({ visible: true });
  if (!(await row.first().isVisible())) await artifact.press("Enter");
  await row.first().waitFor({ timeout }); assert.equal(await row.count(), 1, "The upper layer has one tree row");
  await row.first().press("Enter"); await row.first().and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
  if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
  const toggle = page.locator("[id$=\".visible.input\"]:visible").first(); await toggle.waitFor({ timeout });
  assert.equal(await toggle.getAttribute("aria-pressed"), "true");
  const waitVisible = async (visible: boolean) => {
    const witness = await page.waitForFunction(({ selector, id, visible }) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").some((layer: Layer) => layer.id === id && layer.visible === visible), { selector: composite, id: upper.id, visible }, { timeout, polling: 250 });
    await witness.dispose();
  };
  await toggle.focus(); await page.keyboard.press("Space"); await waitVisible(false);
  const hidden = await gate.exportPixels(page); assert.deepEqual(hidden.info, before.info);
  assert.ok(hidden.data.equals(await visibilityOracle(false)), "Hiding the upper layer must reveal exactly the unchanged lower layer");
  const layers = await stack(); assert.equal(layers.find(layer => layer.id === lower.id)?.visible, true); assert.ok(layers.some(layer => layer.id === upper.id));
  await gate.menu(page, "Edit", "Undo"); await waitVisible(true);
  assert.ok((await gate.exportPixels(page)).data.equals(before.data), "Undo must restore the exact two-layer image");
  await gate.menu(page, "Edit", "Redo"); await waitVisible(false);
  assert.ok((await gate.exportPixels(page)).data.equals(hidden.data), "Redo must restore the exact lower-only image");
  console.log("Passed packed layer visibility with exact Undo and Redo");
}
