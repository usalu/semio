import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-tiff-chooser-fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
const composite = '[data-surface-id$=":raster-composite"]';

/** 🖼️ Uses the real file chooser to import a Sharp-encoded TIFF and checks every pixel. */
export async function verifyRasterTiffChooserPage(page: Page, gate: Gate, filename: "named" | "extensionless" = "named"): Promise<void> {
  await gate.emptyExample(page);
  const layers = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
  const prior = layers.flatMap(row => row.imageKey ? [row.imageKey] : []);
  const { width, height } = fixture;
  const raw = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) raw.set([(x * 7 + y * 3) & 255, (x ^ y) & 255, ((x * y) >> 4) & 255, 255], (y * width + x) * 4);
  const bytes = await sharp(raw, { raw: { width, height, channels: 4 } }).tiff({ compression: "none" }).toBuffer();
  const image = sharp(bytes);
  assert.equal((await image.metadata()).format, "tiff");
  const decoded = await image.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([decoded.info.width, decoded.info.height, decoded.info.channels], [width, height, 4]);
  assert.ok(decoded.data.equals(raw), "Sharp must independently decode the TIFF exactly");
  const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
  if (await file.getAttribute("aria-expanded") !== "true") await file.click();
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser", { timeout: 180_000 }),
    page.getByRole("menu").getByRole("menuitem", { name: /Import Image/u }).click(),
  ]);
  await chooser.setFiles({ name: filename === "extensionless" ? fixture.extensionlessName : fixture.name, mimeType: fixture.mime, buffer: bytes });
  await gate.waitForImport(page, prior);
  const actual = await gate.exportPixels(page);
  assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [...fixture.canvas, 4]);
  const expected = Buffer.alloc(actual.data.length);
  const left = (actual.info.width - width) / 2, top = (actual.info.height - height) / 2;
  for (let y = 0; y < height; y++) decoded.data.copy(expected, ((top + y) * actual.info.width + left) * 4, y * width * 4, (y + 1) * width * 4);
  assert.ok(actual.data.equals(expected), "Imported TIFF must match every independently decoded pixel");
}
