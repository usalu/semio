import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};
const composite = '[data-surface-id$=":raster-composite"]';

/** 🖼️ Imports a real lossless WebP and compares every composite pixel to Sharp's independent decode. */
export async function verifyRasterWebpImport(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const layers = JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
  const previous = layers.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const width = 96, height = 80;
  const raw = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = (y * width + x) * 4;
    raw[at] = (x * 7 + y * 3) & 255;
    raw[at + 1] = (x ^ y) & 255;
    raw[at + 2] = ((x * y) >> 4) & 255;
    raw[at + 3] = 255;
  }
  const bytes = await sharp(raw, { raw: { width, height, channels: 4 } }).webp({ lossless: true }).toBuffer();
  const decoder = sharp(bytes);
  assert.equal((await decoder.metadata()).format, "webp");
  const decoded = await decoder.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(decoded.info.width, width); assert.equal(decoded.info.height, height); assert.equal(decoded.info.channels, 4);
  assert.ok(decoded.data.equals(raw), "The lossless WebP fixture must independently decode exactly");
  const encoded = bytes.toString("base64");
  const delivered = await page.evaluate(`(async () => {
    const picked = await window.__h.pick("Import Image");
    if (picked !== "ok") return picked;
    const bytes = Uint8Array.from(atob(${JSON.stringify(encoded)}), c => c.charCodeAt(0));
    return window.__h.give(new Blob([bytes], { type: "image/webp" }), "sharp-lossless.webp");
  })()`);
  assert.equal(delivered, `fed sharp-lossless.webp ${bytes.length}`);
  await gate.waitForImport(page, previous);
  const actual = await gate.exportPixels(page);
  assert.equal(actual.info.width, 512); assert.equal(actual.info.height, 512); assert.equal(actual.info.channels, 4);
  const expected = Buffer.alloc(512 * 512 * 4);
  for (let y = 0; y < height; y++) decoded.data.copy(expected, ((512 - height) / 2 + y) * 512 * 4 + (512 - width) / 2 * 4, y * width * 4, (y + 1) * width * 4);
  assert.ok(actual.data.equals(expected), "The imported WebP must match Sharp on every centered pixel");
  console.log("Passed lossless WebP import and exact Sharp pixel comparison.");
}
