import { expect, test } from "bun:test";
import sharp from "sharp";
import { assertRasterSvgPixelsV1 } from "./raster-svg-gate.ts";
import fixture from "./raster-svg-fixture.json" with { type: "json" };

const raster = await sharp(Buffer.from(fixture.gradient)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
const width = fixture.width + 2;
const height = fixture.height + 2;
const centered = Buffer.alloc(width * height * 4);
for (let row = 0; row < fixture.height; row++) {
  raster.data.copy(centered, ((row + 1) * width + 1) * 4, row * fixture.width * 4, (row + 1) * fixture.width * 4);
}
const firstPixel = (width + 1) * 4;
const exported = (data: Buffer) => ({ data, info: { width, height, channels: 4 } });

test("accepts the observed Chromium rounding for a centered opaque gradient", () => {
  expect([...raster.data.subarray(0, 4)]).toEqual([247, 0, 8, 255]);
  const actual = Buffer.from(centered);
  actual[firstPixel + 2] = 7;
  expect(() => assertRasterSvgPixelsV1(exported(actual), raster, "chooser")).not.toThrow();
  expect(() => assertRasterSvgPixelsV1(exported(actual), raster, "drop")).toThrow("SVG pixels differ");
});

test("rejects larger color changes, alpha changes and pixels outside the placed gradient", () => {
  for (const [offset, value] of [[firstPixel + 2, 6], [firstPixel + 3, 254], [0, 1]] as const) {
    const actual = Buffer.from(centered);
    actual[offset] = value;
    expect(() => assertRasterSvgPixelsV1(exported(actual), raster, "chooser")).toThrow("SVG pixels differ");
  }
});
