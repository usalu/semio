import { expect, test } from "bun:test";
import sharp from "sharp";
import { drawCanvasOriginalV1 } from "../../🎨️paint/🟦️.ts";
import fixture from "../🧫️fixtures/original-cache.json";

test("the sharper stored image paints through the current raster lane without enumerating the image cache", async () => {
  class Lookup extends Map<string, HTMLImageElement> {
    override [Symbol.iterator](): MapIterator<[string, HTMLImageElement]> {
      throw new Error("painting an original must not enumerate unrelated images");
    }
  }
  const preview = { complete: true, naturalWidth: 8, naturalHeight: 8 } as HTMLImageElement;
  const original = { complete: true, naturalWidth: fixture.originalWidth, naturalHeight: fixture.originalHeight } as HTMLImageElement;
  const cache = new Lookup([[fixture.rasterSource, preview]]);
  const calls: unknown[][] = [];
  const ctx = { save() {}, restore() {}, drawImage(...args: unknown[]) { calls.push(args); } } as unknown as CanvasRenderingContext2D;
  drawCanvasOriginalV1(ctx, {
    image: { assetId: fixture.asset, width: fixture.destination[0], height: fixture.destination[1], originalWindow: fixture.crop as [number, number, number, number] },
  }, original, cache, 1, new Map([[fixture.asset, fixture.rasterSource]]));
  expect(calls).toEqual([[original, ...fixture.expectedDrawArgs]]);
  expect(cache.get(fixture.rasterSource)).toBe(preview);
  const [, left, top, width, height] = calls[0]! as [HTMLImageElement, number, number, number, number];
  const pixels = Buffer.alloc(fixture.originalWidth * fixture.originalHeight * 3);
  for (let i = 0; i < pixels.length / 3; i++) {
    pixels[i * 3] = i % fixture.originalWidth;
    pixels[i * 3 + 1] = Math.floor(i / fixture.originalWidth);
  }
  const clipped = await sharp(pixels, { raw: { width: fixture.originalWidth, height: fixture.originalHeight, channels: 3 } })
    .extract({ left, top, width, height }).raw().toBuffer({ resolveWithObject: true });
  expect([clipped.info.width, clipped.info.height, ...clipped.data.subarray(0, 3)]).toEqual([32, 16, 16, 8, 0]);
});
