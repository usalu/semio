import assert from "node:assert/strict";
import { setTimeout as delay } from "node:timers/promises";
import type { Page } from "playwright";
import sharp from "sharp";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import fixture from "./raster-opacity-fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  menu(page: Page, group: string, label: string): Promise<void>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};
type Layer = { id: string; name: string; imageKey?: string; opacity?: number };
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000;

/** 🧮️ Checks the source-over fixture against an independent Sharp composite. */
export async function opacityOracle(): Promise<number[]> {
  const { lower, upper, opacity, expected, sharpTolerance } = fixture;
  const ab = lower[3]! / 255, as = upper[3]! / 255 * opacity, ao = as + ab * (1 - as);
  const rgba = [...lower.slice(0, 3).map((value, i) => Math.round((upper[i]! * as + value * ab * (1 - as)) / ao)), Math.round(ao * 255)];
  assert.deepEqual(rgba, expected);
  const third = await sharp(Buffer.from(lower), { raw: { width: 1, height: 1, channels: 4 } })
    .composite([{ input: Buffer.from([...upper.slice(0, 3), Math.round(upper[3]! * opacity)]), raw: { width: 1, height: 1, channels: 4 }, blend: "over" }]).raw().toBuffer();
  rgba.forEach((value, i) => assert.ok(Math.abs(value - third[i]!) <= sharpTolerance));
  return rgba;
}

/** 🌫️ Edits the selected imported layer in Inspection and verifies its pixels and history. */
export async function verifyRasterOpacity(page: Page, gate: Gate): Promise<void> {
  const rgba = await opacityOracle();
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const stack = async (): Promise<Layer[]> => JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]");
  const keys = async () => (await stack()).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const importColor = async (color: number[], name: string) => {
    const prior = await keys();
    const [width, height] = fixture.size;
    const pixels = Buffer.alloc(width! * height! * 4);
    for (let i = 0; i < pixels.length; i += 4) pixels.set(color, i);
    const png = await sharp(pixels, { raw: { width: width!, height: height!, channels: 4 } }).png().toBuffer();
    const fed = await page.evaluate(async ({ base64, name }) => {
      const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
      const picked = await (window as any).__h.pick("Import Image");
      return picked === "ok" ? (window as any).__h.give(new Blob([bytes], { type: "image/png" }), name) : picked;
    }, { base64: png.toString("base64"), name });
    assert.match(String(fed), new RegExp("^fed " + name + " "));
    await gate.waitForImport(page, prior);
    const layer = (await stack()).find(item => item.imageKey && !prior.includes(item.imageKey));
    assert.ok(layer?.imageKey);
    return layer;
  };
  await importColor(fixture.lower, "opacity-lower.png");
  const upper = await importColor(fixture.upper, "opacity-upper.png");
  const { row, panel } = await artifactLayer(page, upper.name);
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  await panel.press("Enter");
  const [width, height] = fixture.canvas, [w, h] = fixture.size;
  const left = (width! - w!) / 2, top = (height! - h!) / 2;
  const expectedPixels = (color: number[]) => {
    const pixels = Buffer.alloc(width! * height! * 4);
    for (let y = 0; y < h!; y++) for (let x = 0; x < w!; x++) pixels.set(color, ((top + y) * width! + left + x) * 4);
    return pixels;
  };
  const matches = (actual: Buffer, expected: Buffer) => actual.length === expected.length && actual.every((value, i) => {
    const x = Math.floor(i / 4) % width!, y = Math.floor(i / 4 / width!);
    return Math.abs(value - expected[i]!) <= (x >= left && x < left + w! && y >= top && y < top + h! ? fixture.pixelTolerance : 0);
  });
  const settled = async (test: (pixels: Pixels) => boolean) => {
    const deadline = Date.now() + timeout;
    let pixels = await gate.exportPixels(page);
    while (!test(pixels) && Date.now() < deadline) {
      await delay(250);
      pixels = await gate.exportPixels(page);
    }
    assert.ok(test(pixels), "Export did not settle to the expected pixels");
    return pixels;
  };
  const lowerAlpha = fixture.lower[3]! / 255, upperAlpha = fixture.upper[3]! / 255;
  const alpha = upperAlpha + lowerAlpha * (1 - upperAlpha);
  const full = [...fixture.lower.slice(0, 3).map((value, i) => Math.round((fixture.upper[i]! * upperAlpha + value * lowerAlpha * (1 - upperAlpha)) / alpha)), Math.round(alpha * 255)];
  const before = await settled(pixels => matches(pixels.data, expectedPixels(full)));
  assert.deepEqual([before.info.width, before.info.height, before.info.channels], [...fixture.canvas, 4]);
  const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
  if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
  const input = page.locator('input[id$=".opacity.input"]:visible').first();
  await input.waitFor({ timeout });
  assert.ok(await input.isEnabled(), "Selected upper layer must be editable in Inspection");
  assert.equal(Number(await input.inputValue()), 1);
  const waitOpacity = async (value: number) => {
    const witness = await page.waitForFunction(({ selector, id, value }) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").some((layer: Layer) => layer.id === id && layer.opacity === value), { selector: composite, id: upper.id, value }, { timeout, polling: 250 });
    await witness.dispose();
  };
  await input.fill(String(fixture.opacity));
  await input.press("Tab");
  await waitOpacity(fixture.opacity);
  const expected = expectedPixels(rgba);
  const after = await settled(pixels => matches(pixels.data, expected));
  await gate.menu(page, "Edit", "Undo");
  await waitOpacity(1);
  await settled(pixels => pixels.data.equals(before.data));
  await gate.menu(page, "Edit", "Redo");
  await waitOpacity(fixture.opacity);
  await settled(pixels => pixels.data.equals(after.data));
}
