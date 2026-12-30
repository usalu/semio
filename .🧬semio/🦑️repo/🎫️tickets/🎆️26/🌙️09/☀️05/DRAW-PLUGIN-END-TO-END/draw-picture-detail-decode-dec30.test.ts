import { expect, test } from "bun:test";
import sharp from "sharp";
import { admitPicture, AssetPixelsJob, cachedPicture, pictureKey, pictureOriginal } from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🔍️raster-quality/🧫️fixtures/🔣️.json";

test("real Draw decoding keeps independent 2048 and 3072 rasters for one unchanged original", async () => {
  const [width, height] = fixture.cases[0]!.source;
  const pixels = Buffer.alloc(width! * height! * 4);
  for (let y = 0; y < height!; y++) for (let x = 0; x < width!; x++) {
    const at = (y * width! + x) * 4;
    pixels[at] = x < width! / 2 ? (x % 3 === 0 ? 240 : 12) : 73;
    pixels[at + 1] = x < width! / 2 ? 80 : 143;
    pixels[at + 2] = y < height! / 2 ? 35 : 187;
    pixels[at + 3] = 255;
  }
  const bytes = await sharp(pixels, { raw: { width: width!, height: height!, channels: 4 } }).png().toBuffer();
  const asset = admitPicture(new Uint8Array(bytes));
  const original = Uint8Array.from(pictureOriginal(asset));
  const key = pictureKey(asset);
  const grant = { maximumItems: 4096, maximumCopyBytes: 16_777_216, maximumCapacityBytes: 16_777_216, maximumReleaseBytes: 16_777_216, maximumDepth: 256 };
  const expected = await sharp(original).metadata();
  expect([expected.width, expected.height]).toEqual([width, height]);

  const decoded = [fixture.base, fixture.detail].map(side => {
    const job = new AssetPixelsJob(asset, side);
    for (let turn = 0; !job.result() && turn < 4096; turn++) job.advance(grant);
    const image = job.result();
    expect(image).toBeDefined();
    expect([image?.width, image?.height]).toEqual([side, Math.floor(height! * side / width!)]);
    expect(cachedPicture(key, side)).toBe(image);
    return image!;
  });
  const [preview, detail] = decoded;
  const span = (data: Uint8Array, from: number, to: number) => {
    const red = Array.from({ length: to - from }, (_, i) => data[(from + i) * 4]!);
    return Math.max(...red) - Math.min(...red);
  };
  expect(span(detail!.pixels, 40, 100)).toBeGreaterThan(span(preview!.pixels, 40, 100));
  expect(cachedPicture(key, fixture.base)).toBe(preview);
  expect(pictureOriginal(asset)).toEqual(original);
});
