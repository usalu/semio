/** 🖼️ Imports the shared SVG fixture through Draw and measures the exported PNG with Sharp. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";
import { openCommandForm, openCommandRow } from "./🎛️commands.mjs";

export async function assertDrawSvgImportRasterV1(page, { exportCommand, svg, colourRgb, waitForImport, output }) {
  const row = await openCommandRow(page, { ...exportCommand, command: "importDocument" });
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30000 }), row.click()]);
  await chooser.setFiles({ name: "journey.svg", mimeType: "image/svg+xml", buffer: Buffer.from(svg) });
  await waitForImport();

  const form = await openCommandForm(page, exportCommand);
  await form.arg("format").click();
  await page.getByRole("option", { name: "PNG", exact: true }).click();
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 120000 }), form.execute.click()]);
  assert.equal(await download.failure(), null, "Draw failed to download the imported SVG as PNG");
  await download.saveAs(output);
  return inspectDrawSvgImportRasterV1(await readFile(output), svg, colourRgb);
}

export async function inspectDrawSvgImportRasterV1(bytes, svg, colourRgb) {
  assert.equal((await sharp(bytes).metadata()).format, "png");
  const decode = input => sharp(input).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const [actual, reference] = await Promise.all([decode(bytes), decode(Buffer.from(svg))]);
  const { width, height } = reference.info;
  assert.deepEqual([actual.info.width, actual.info.height], [width, height], "Draw's PNG extent differs from the imported SVG");
  const solidColour = (pixels, index) => pixels[index + 3] > 240 &&
    colourRgb.every((value, channel) => Math.abs(pixels[index + channel] - value) <= 8);
  let painted = 0;
  for (let index = 0; index < reference.data.length; index += 4) {
    const expected = solidColour(reference.data, index);
    if (expected !== solidColour(actual.data, index)) assert.fail(`Draw's exported PNG pixel ${index / 4} differs from the imported SVG`);
    if (expected) painted++;
  }
  assert(painted > 100, `The SVG control must contain its solid colour, counted ${painted}`);
  return { width, height, painted };
}
