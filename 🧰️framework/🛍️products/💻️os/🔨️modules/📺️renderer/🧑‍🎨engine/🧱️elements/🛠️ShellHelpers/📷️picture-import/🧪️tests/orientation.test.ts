import { expect, test } from "bun:test";
import sharp from "sharp";
import { drawPictureOrientationV1, readWebpOrientationV1 } from "../🧭️webp-orientation/🟦️.ts";
import cases from "../🧫️fixtures/orientation.json";

for (const [orientation, expected] of cases as [number, number[]][]) test(`orients WebP pixels like sharp for EXIF ${orientation}`, async () => {
  const values = [1, 2, 3, 4, 5, 6];
  const bytes = await sharp(Buffer.from(values.flatMap(x => [x, x, x])), { raw: { width: 3, height: 2, channels: 3 } }).withMetadata({ orientation }).webp({ lossless: true }).toBuffer();
  const actual = await readWebpOrientationV1(new Blob([new Uint8Array(bytes)]));
  expect(actual).toBe(orientation);
  const { data, info } = await sharp(bytes).autoOrient().raw().toBuffer({ resolveWithObject: true });
  expect([...data].filter((_, i) => i % info.channels === 0)).toEqual(expected);
  const pixels: number[] = [];
  let matrix = [1, 0, 0, 1, 0, 0];
  const context = {
    save() {}, restore() {},
    transform(...values: number[]) { matrix = values; },
    drawImage(_image: unknown, _x: number, _y: number, width: number, height: number) {
      expect([width, height]).toEqual([3, 2]);
      const [a, b, c, d, tx, ty] = matrix;
      values.forEach((value, i) => {
        const x = i % 3 + .5, y = Math.floor(i / 3) + .5;
        pixels[Math.floor(a * x + c * y + tx) + info.width * Math.floor(b * x + d * y + ty)] = value;
      });
    },
  };
  drawPictureOrientationV1(context as unknown as OffscreenCanvasRenderingContext2D, {} as ImageBitmap, info.width, info.height, actual);
  expect(pixels).toEqual(expected);
});
