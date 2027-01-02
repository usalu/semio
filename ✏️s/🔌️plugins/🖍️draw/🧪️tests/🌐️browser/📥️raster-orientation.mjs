/** 🖼️ Checks image orientation through the real file picker and Draw's PNG export. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";
import { openCommandForm } from "./🎛️commands.mjs";
import fixture from "./📥️raster-orientation.json" with { type: "json" };

/** 🎨️ Builds a non-square image whose four colours distinguish rotation from reflection. */
export async function makeRasterOrientationReferenceV1(format = "jpeg") {
  const { width, height, orientation, colours } = fixture;
  const pixels = Buffer.alloc(width * height * 3);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const colour = Number(x >= width / 2) + 2 * Number(y >= height / 2);
      pixels.set(colours[colour], (y * width + x) * 3);
    }
  }
  const image = sharp(pixels, { raw: { width, height, channels: 3 } }).withMetadata({ orientation });
  const input = await (format === "webp" ? image.webp({ lossless: true }) : image.jpeg({ quality: 100, chromaSubsampling: "4:4:4" })).toBuffer();
  const upright = await sharp(input).autoOrient().png().toBuffer();
  return { input, upright };
}

async function rasterColourRegions(png) {
  const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const regions = fixture.colours.map(() => ({ left: info.width, top: info.height, right: -1, bottom: -1, pixels: 0 }));
  for (let y = 0; y < info.height; y++) {
    for (let x = 0; x < info.width; x++) {
      const at = (y * info.width + x) * 4;
      if (data[at + 3] < 250) continue;
      const match = fixture.colours.findIndex(colour => colour.every((value, channel) => Math.abs(data[at + channel] - value) <= fixture.tolerance));
      if (match < 0) continue;
      const region = regions[match];
      region.left = Math.min(region.left, x);
      region.right = Math.max(region.right, x);
      region.top = Math.min(region.top, y);
      region.bottom = Math.max(region.bottom, y);
      region.pixels++;
    }
  }
  assert(regions.every(region => region.pixels > 0), "All four imported colours must be present in Draw's PNG");
  const left = Math.min(...regions.map(region => region.left)), top = Math.min(...regions.map(region => region.top));
  const relative = regions.map(region => ({ ...region, left: region.left - left, right: region.right - left, top: region.top - top, bottom: region.bottom - top }));
  return {
    width: 1 + Math.max(...relative.map(region => region.right)),
    height: 1 + Math.max(...relative.map(region => region.bottom)),
    regions: relative,
  };
}

/** 📏️ Compares the imported pixels in document coordinates, independent of placement within the artboard. */
export async function assertDrawRasterOrientationPixelsV1(png, upright) {
  assert.equal((await sharp(png).metadata()).format, "png");
  const [actual, reference] = await Promise.all([rasterColourRegions(png), rasterColourRegions(upright)]);
  assert.deepEqual(actual, reference, "Draw's exported PNG must have the upright source's extent, colour positions and solid pixel counts");
  return actual;
}

/** 🏷️ Maps the requested fixture to its picker name and MIME. */
export function rasterOrientationFormatV1(format = "jpeg") {
  if (format === "jpeg") return { name: "orientation.jpg", mimeType: "image/jpeg" };
  if (format === "webp") return { name: "orientation.webp", mimeType: "image/webp" };
  throw new RangeError("Unsupported raster orientation format");
}

/** 🌐️ Imports one oriented image and compares its exported pixels before and, when requested, after reload. */
export async function assertDrawRasterOrientationV1(page, { exportCommand, locale, waitForImport, waitForRestore, output, format = "jpeg", reload }) {
  const selected = rasterOrientationFormatV1(format);
  const { input, upright } = await makeRasterOrientationReferenceV1(format);
  const form = await openCommandForm(page, { ...exportCommand, category: "document", command: "addLayer" });
  await form.arg("kind").click();
  await page.getByRole("option", { name: fixture.imageOption[locale], exact: true }).click();
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), form.execute.click()]);
  await chooser.setFiles({ ...selected, buffer: input });
  await waitForImport();
  const checkPixels = async (path) => {
    const png = await openCommandForm(page, exportCommand);
    await png.arg("format").click();
    await page.getByRole("option", { name: "PNG", exact: true }).click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), png.execute.click()]);
    assert.equal(await download.failure(), null, "Draw failed to download the imported " + format + " as PNG");
    if (path) await download.saveAs(path);
    return assertDrawRasterOrientationPixelsV1(await readFile(path ?? await download.path()), upright);
  };
  const measured = await checkPixels(output);
  await page.locator('[data-surface-role="editor"] [data-drawing-surface]:visible').first().focus();
  await page.keyboard.press("ControlOrMeta+z");
  await waitForRestore();
  if (reload) {
    await page.keyboard.press("ControlOrMeta+Shift+z");
    await waitForImport();
    await reload();
    await waitForImport();
    await checkPixels();
    await page.locator('[data-surface-role="editor"] [data-drawing-surface]:visible').first().focus();
    await page.keyboard.press("ControlOrMeta+z");
    await waitForRestore();
  }
  return measured;
}
