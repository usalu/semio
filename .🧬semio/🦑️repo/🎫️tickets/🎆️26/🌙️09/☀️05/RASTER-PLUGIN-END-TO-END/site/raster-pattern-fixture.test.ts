/** 🧪️ Checks generated images against shared pixel samples and the Sharp decoder. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./raster-pattern-fixture.json" with { type: "json" };
import { patternImage } from "./raster-pattern-fixture.ts";

test("🖼️ PNG fixture retains the established canvas pattern", async () => {
  const png = await patternImage(fixture.width, fixture.height, "png");
  const decoded = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([decoded.info.width, decoded.info.height]).toEqual([fixture.width, fixture.height]);
  for (const sample of fixture.samples) expect([...decoded.data.subarray((sample.y * fixture.width + sample.x) * 4, (sample.y * fixture.width + sample.x) * 4 + 4)]).toEqual(sample.rgba);
});

test("📷️ JPEG fixture has the requested dimensions", async () => {
  const jpeg = await patternImage(fixture.width, fixture.height, "jpeg");
  const metadata = await sharp(jpeg).metadata();
  expect([metadata.format, metadata.width, metadata.height]).toEqual(["jpeg", fixture.width, fixture.height]);
});

test("🛑️ fixture preparation observes cancellation", async () => {
  const controller = new AbortController(); controller.abort();
  await expect(patternImage(fixture.width, fixture.height, "png", controller.signal)).rejects.toThrow();
});

test("📏️ full-size photographs fit the gate's file limit", async () => {
  for (const format of ["png", "jpeg"] as const) {
    const data = await patternImage(4000, 3000, format);
    const info = await sharp(data).metadata();
    expect([info.format, info.width, info.height]).toEqual([format, 4000, 3000]);
    expect(data.length).toBeLessThanOrEqual(16 * 1024 * 1024);
  }
}, 120_000);
