import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/🎨️colour/🧪️tests/png-orientation.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  waitForImport(page: Page, existing: string[]): Promise<void>;
};
const surface = '[data-surface-id$=":raster-composite"]';

/** 🧭️ Doubles the native fixture for integer-pixel placement in an even canvas. */
export async function makeRasterOrientedPngV1(orientation: 2 | 6): Promise<{ bytes: Buffer; upright: Pixels }> {
  const row = fixture.cases.find(entry => entry.orientation === orientation);
  assert.ok(row);
  const input = Buffer.from(row.file, "base64");
  const baseline = await sharp(input).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([baseline.info.width, baseline.info.height, ...baseline.data], [row.width, row.height, ...row.rgba]);
  const stored = await sharp(input).metadata();
  assert.equal(stored.orientation, row.orientation);
  assert.ok(stored.width && stored.height);
  const enlarged = await sharp(input).resize(stored.width * 2, stored.height * 2, { kernel: "nearest" }).png().toBuffer();
  const orientationAt = input.indexOf("eXIf");
  assert.ok(orientationAt >= 4);
  const chunkStart = orientationAt - 4;
  const chunkEnd = orientationAt + 8 + input.readUInt32BE(chunkStart);
  const ihdrEnd = 8 + 12 + enlarged.readUInt32BE(8);
  const bytes = Buffer.concat([enlarged.subarray(0, ihdrEnd), input.subarray(chunkStart, chunkEnd), enlarged.subarray(ihdrEnd)]);
  const upright = await sharp(bytes).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([upright.info.width, upright.info.height, upright.info.channels], [row.width * 2, row.height * 2, 4]);
  return { bytes, upright };
}

/** 🖼️ Checks native PNG chooser decoding against every pixel of an independently oriented reference. */
export async function verifyRasterOrientedPngChooser(page: Page, gate: Gate, orientation: 2 | 6): Promise<void> {
  const { bytes, upright } = await makeRasterOrientedPngV1(orientation);
  await gate.emptyExample(page);
  const layers = JSON.parse(await page.locator(surface).first().getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
  const previous = layers.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
  if (await file.getAttribute("aria-expanded") !== "true") await file.click();
  const [chooser] = await Promise.all([
    page.waitForEvent("filechooser", { timeout: 180_000 }),
    page.getByRole("menu").getByRole("menuitem", { name: /Import Image/u }).click(),
  ]);
  await chooser.setFiles({ name: `orientation-${orientation}.png`, mimeType: "image/png", buffer: bytes });
  await gate.waitForImport(page, previous);
  const actual = await gate.exportPixels(page);
  assert.deepEqual([actual.info.width, actual.info.height, actual.info.channels], [512, 512, 4]);
  const expected = Buffer.alloc(actual.data.length);
  const { width, height } = upright.info;
  const left = (actual.info.width - width) / 2, top = (actual.info.height - height) / 2;
  for (let y = 0; y < height; y++) upright.data.copy(expected, ((top + y) * actual.info.width + left) * 4, y * width * 4, (y + 1) * width * 4);
  assert.ok(actual.data.equals(expected), "Native PNG import must apply EXIF orientation to the exact committed pixels");
}
