import assert from "node:assert/strict";
import type { Browser, Page } from "playwright";
import sharp from "sharp";
import { composite, readDownload } from "../🔬️raster-check-driver.ts";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { emptyExample } from "./raster-release-browser.ts";

const timeout = 180_000;

async function menu(page: Page, label: string) {
  await page.locator("[role=menubar] button").filter({ hasText: /^File$/ }).first().click();
  await page.locator("[role=menu] [role^=menuitem]").filter({ hasText: new RegExp("^\\d?" + label + "…?$") }).first().click({ timeout: 15_000 });
}

async function exportFile(page: Page, label: string) {
  const pending = page.waitForEvent("download", { timeout });
  await menu(page, label);
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  const staged = await Promise.race([pending.then(() => false), execute.waitFor({ timeout: 15_000 }).then(() => true)]);
  if (staged) await execute.click();
  const file = await pending;
  return { name: file.suggestedFilename(), bytes: await readDownload(file) };
}

/** 🖼️ Checks real browser JPEG and lossless WebP exports against an independent fixture. */
export async function verifyRasterBitmapExports(browser: Browser, origin: string): Promise<void> {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  const errors: string[] = [];
  try {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    const response = await page.goto(origin, { waitUntil: "commit", timeout });
    assert.ok(response?.ok(), "Raster entry response failed");
    await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout });
    assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
    await dismissIntroduction(page);
    await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout });
    await emptyExample(page);
    const width = 96, height = 80;
    const expected = Buffer.alloc(width * height * 4);
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4;
      expected[i] = 24 + x * 2; expected[i + 1] = 32 + y * 2; expected[i + 2] = 30 + x + y; expected[i + 3] = 255;
    }
    const input = await sharp(expected, { raw: { width, height, channels: 4 } }).png().toBuffer();
    const pending = page.waitForEvent("filechooser", { timeout });
    await menu(page, "Import Image");
    await (await pending).setFiles({ name: "bitmap-fixture.png", mimeType: "image/png", buffer: input });
    await page.waitForFunction(selector => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name: string; imageKey?: string }[];
      return layers.some(row => row.name === "Imported Image" && row.imageKey);
    }, composite, { timeout });

    const canvas: [number, number] = [512, 512];
    const webp = await exportFile(page, "Export WebP");
    assert.match(webp.name, /\.webp$/i);
    const webpDecoder = sharp(webp.bytes);
    assert.equal((await webpDecoder.metadata()).format, "webp");
    assert.deepEqual(await webpDecoder.metadata().then((found) => [found.width, found.height]), canvas, "An export has the size of the document");
    const webpPixels = await webpDecoder.extract({ left: (canvas[0] - width) / 2, top: (canvas[1] - height) / 2, width, height }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.equal(webpPixels.info.width, width);
    assert.equal(webpPixels.info.height, height);
    assert.equal(webpPixels.info.channels, 4);
    assert.ok(webpPixels.data.equals(expected), "Lossless WebP must reproduce every fixture pixel");

    const jpeg = await exportFile(page, "Export JPEG");
    assert.match(jpeg.name, /\.jpe?g$/i);
    const jpegDecoder = sharp(jpeg.bytes);
    assert.equal((await jpegDecoder.metadata()).format, "jpeg");
    assert.deepEqual(await jpegDecoder.metadata().then((found) => [found.width, found.height]), canvas, "An export has the size of the document");
    const jpegPixels = await jpegDecoder.extract({ left: (canvas[0] - width) / 2, top: (canvas[1] - height) / 2, width, height }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.equal(jpegPixels.info.width, width);
    assert.equal(jpegPixels.info.height, height);
    assert.equal(jpegPixels.info.channels, 4);
    let error = 0;
    for (let i = 0; i < expected.length; i += 4) {
      for (let channel = 0; channel < 3; channel++) error += Math.abs(jpegPixels.data[i + channel]! - expected[i + channel]!);
      assert.equal(jpegPixels.data[i + 3], 255, "JPEG must decode opaque");
    }
    const meanError = error / (width * height * 3);
    assert.ok(meanError <= 12, "JPEG mean channel error must be at most 12; got " + meanError);
    assert.deepEqual(errors, []);
  } finally {
    await context.close().catch(() => undefined);
  }
}
