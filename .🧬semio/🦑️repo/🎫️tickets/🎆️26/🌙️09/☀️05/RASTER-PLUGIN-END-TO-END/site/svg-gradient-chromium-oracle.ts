/** 🎨️ Measures the fixture's renderer variation without loading the editor. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { chromium } from "playwright";
import sharp from "sharp";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import fixture from "./raster-svg-fixture.json" with { type: "json" };

const reference = await sharp(Buffer.from(fixture.gradient)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
const hostSource = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖋️svg-picture/🟦️.ts";
const host = await Bun.build({ entrypoints: [resolve(hostSource)], target: "browser", format: "esm" });
assert.ok(host.success, host.logs.join("\n"));
const bundle = await host.outputs[0]!.text();
const browser = await chromium.launch({ args: [...browserArgs, "--js-flags=--max-old-space-size=96"] });
try {
  const page = await browser.newPage();
  const converted = await page.evaluate(async ({ bundle, source }) => {
    const moduleUrl = URL.createObjectURL(new Blob([bundle], { type: "text/javascript" }));
    try {
      const { svgPictureFileV1 } = await import(moduleUrl);
      const file = new File([source], "fixture.svg", { type: "image/svg+xml" });
      const png = await svgPictureFileV1(file, 1024 * 1024, 1024 * 1024, new AbortController().signal);
      return Array.from(new Uint8Array(await png.arrayBuffer()));
    } finally { URL.revokeObjectURL(moduleUrl); }
  }, { bundle, source: fixture.gradient });
  const image = await sharp(Buffer.from(converted)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.deepEqual([image.info.width, image.info.height, image.info.channels], [fixture.width, fixture.height, 4]);
  assert.deepEqual([reference.info.width, reference.info.height, reference.info.channels], [fixture.width, fixture.height, 4]);
  const actual = [...image.data];
  const channelDeltas = actual.map((channel, index) => Math.abs(channel - reference.data[index]!));
  console.log(JSON.stringify({
    differentChannels: channelDeltas.filter(delta => delta !== 0).length,
    maximumDelta: Math.max(...channelDeltas),
    chromiumSamples: actual.slice(0, 24),
    sharpSamples: [...reference.data.subarray(0, 24)],
  }));
} finally { await browser.close(); }
