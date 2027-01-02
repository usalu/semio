import { expect, test } from "bun:test";
import sharp from "sharp";
import fixture from "./✂️crop-pixels.json" with { type: "json" };
import { assertCropPixelsV1, assertRenderedCropV1, cropFixturePngV1, cropFrameV1, cropPointerV1, cropLeftSampleV1 } from "./✂️crop-pixels.mjs";

test("asymmetric PNG crop preserves the independently authored pixel positions", async () => {
  const source = await cropFixturePngV1(fixture);
  const cropped = await sharp(source).extract(fixture.crop).png().toBuffer();
  const { data, info } = await sharp(cropped).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  expect([info.width, info.height]).toEqual([fixture.crop.width, fixture.crop.height]);
  for (const sample of fixture.samples) {
    const offset = (sample.y * info.width + sample.x) * info.channels;
    expect([...data.subarray(offset, offset + 4)]).toEqual(sample.rgba);
  }
  await expect(assertCropPixelsV1(cropped, fixture)).resolves.toBeUndefined();
  const wrong = await sharp(source).extract({ ...fixture.crop, left: 0 }).png().toBuffer();
  await expect(assertCropPixelsV1(wrong, fixture)).rejects.toThrow();
});

test("rendered oracle measures a scaled raster and rejects the wrong source region", async () => {
  const source = await cropFixturePngV1(fixture);
  const framed = await sharp(source).resize(192, 128, { kernel: "nearest" }).extend({ left: 15, right: 15, top: 10, bottom: 10, background: "#ffffff" }).png().toBuffer();
  const frame = await cropFrameV1(framed, fixture);
  expect(frame).toEqual({ left: 15, top: 10, right: 206, bottom: 137, width: 222, height: 148 });
  expect(cropPointerV1(frame, { x: 100, y: 50, width: 111, height: 74 })).toEqual({ x: 107.5, y: 87, delta: 33, painted: 192 });
  expect(await cropLeftSampleV1(framed, frame, fixture)).toBe(true);
  const preview = await sharp({ create: { width: 222, height: 148, channels: 4, background: "#ffffff" } }).composite([{ input: await sharp(source).extract(fixture.crop).resize(128, 128, { kernel: "nearest" }).png().toBuffer(), left: 79, top: 10 }]).png().toBuffer();
  expect(await cropLeftSampleV1(preview, frame, fixture)).toBe(false);
  const correct = await sharp(source).extract(fixture.crop).resize(128, 128, { kernel: "nearest" }).extend({ left: 15, right: 15, top: 10, bottom: 10, background: "#ffffff" }).png().toBuffer();
  await expect(assertRenderedCropV1(correct, fixture)).resolves.toBeUndefined();
  const wrong = await sharp(source).extract({ ...fixture.crop, left: 0 }).resize(128, 128, { kernel: "nearest" }).png().toBuffer();
  await expect(assertRenderedCropV1(wrong, fixture)).rejects.toThrow();
});

test("crop pixel acceptance rejects stretched output and erased tile interiors", async () => {
  const source = await cropFixturePngV1(fixture);
  const cropped = await sharp(source).extract(fixture.crop).png().toBuffer();
  const stretched = await sharp(cropped).resize(144, 128, { fit: "fill", kernel: "nearest" }).png().toBuffer();
  await expect(assertRenderedCropV1(stretched, fixture)).rejects.toThrow("aspect ratio");
  const erased = await sharp(cropped).composite([{
    input: { create: { width: 7, height: 7, channels: 4, background: "#ffffff" } }, left: 7, top: 7,
  }]).png().toBuffer();
  await expect(assertRenderedCropV1(erased, fixture)).rejects.toThrow("crop interior");
});
