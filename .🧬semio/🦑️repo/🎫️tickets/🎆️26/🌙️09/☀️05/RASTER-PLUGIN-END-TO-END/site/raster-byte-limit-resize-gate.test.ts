import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./raster-byte-limit-resize.json" with { type: "json" };
import { makeRasterByteLimitPngV1 } from "./raster-byte-limit-resize-gate.ts";

test("the byte-limit fixture has valid PNG pixels and yields the offered size below the byte ceiling", async () => {
  const source = await makeRasterByteLimitPngV1();
  expect(source.byteLength).toBe(fixture.fileBytes);
  expect(source.byteLength).toBeGreaterThan(fixture.maximumBytes);
  const input = await sharp(source).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([input.info.width, input.info.height, input.info.channels]).toEqual([fixture.inputSide, fixture.inputSide, 4]);
  expect(input.data).toEqual(Buffer.alloc(input.data.length, Buffer.from(fixture.rgba)));
  const fitted = Math.floor(fixture.inputSide * Math.sqrt(fixture.maximumBytes / fixture.fileBytes));
  expect(fitted).toBe(fixture.outputSide);
  const scaled = await sharp(source).resize(fitted, fitted).png().toBuffer();
  expect(scaled.byteLength).toBeLessThan(fixture.maximumBytes);
  expect(await sharp(scaled).ensureAlpha().raw().toBuffer()).toEqual(Buffer.alloc(fitted * fitted * 4, Buffer.from(fixture.rgba)));
});
