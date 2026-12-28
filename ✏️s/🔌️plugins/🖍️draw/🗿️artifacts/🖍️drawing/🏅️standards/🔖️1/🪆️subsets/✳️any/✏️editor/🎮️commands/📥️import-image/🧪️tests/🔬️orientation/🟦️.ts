/** 🧪️ An admitted picture is shown upright: every EXIF orientation of PNG and JPEG against `sharp`; a broken one is ignored. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { admitPicture, AssetPixelsJob } from "../../../../../🧬️schema/🖼️picture-pixels/🟦️.ts";

const tiff = (orientation: number) => [0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0];
const crc = (bytes: Buffer) => {
  let value = 0xffffffff;
  for (const byte of bytes) { value ^= byte; for (let bit = 0; bit < 8; bit++) value = value & 1 ? (value >>> 1) ^ 0xedb88320 : value >>> 1; }
  return ~value >>> 0;
};
const word = (value: number, length: 2 | 4) => Buffer.from(Array.from({ length }, (_, at) => value >>> (8 * (length - 1 - at)) & 255));
const tagged = (mime: string, encoded: Buffer, orientation: number) => {
  if (mime === "image/jpeg") {
    const body = Buffer.concat([Buffer.from("Exif\0\0"), Buffer.from(tiff(orientation))]);
    return Buffer.concat([encoded.subarray(0, 2), Buffer.from([0xff, 0xe1]), word(body.length + 2, 2), body, encoded.subarray(2)]);
  }
  const body = Buffer.concat([Buffer.from("eXIf"), Buffer.from(tiff(orientation))]);
  return Buffer.concat([encoded.subarray(0, 33), word(body.length - 4, 4), body, word(crc(body), 4), encoded.subarray(33)]);
};
const grant = { maximumItems: 4096, maximumCopyBytes: 1 << 24, maximumCapacityBytes: 1 << 24, maximumReleaseBytes: 1 << 24, maximumDepth: 256 };
const admit = (bytes: Buffer) => {
  const asset = admitPicture(bytes), job = new AssetPixelsJob(asset);
  while (!job.advance(grant).progress.done) {}
  return { width: asset.width, height: asset.height, pixels: Array.from(job.result()!.pixels) };
};
const reference = async (bytes: Buffer) => {
  const { data, info } = await sharp(bytes).autoOrient().ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { width: info.width, height: info.height, pixels: [...data] };
};
const source = () => sharp(Buffer.alloc(16 * 8 * 3, 0).map((_, at) => (at % 3 === 0 ? (at / 3) % 16 < 8 : Math.floor(at / 48) < 4) ? 255 : 0), { raw: { width: 16, height: 8, channels: 3 } });

test("all eight orientations of PNG and JPEG arrive upright", async () => {
  for (const [mime, encoded, tolerance] of [["image/png", await source().png().toBuffer(), 0], ["image/jpeg", await source().jpeg({ quality: 100, chromaSubsampling: "4:4:4" }).toBuffer(), 4]] as const) {
    for (let orientation = 1; orientation <= 8; orientation++) {
      const bytes = tagged(mime, encoded, orientation);
      const actual = admit(bytes), expected = await reference(bytes);
      expect([actual.width, actual.height]).toEqual([expected.width, expected.height]);
      expect(Math.max(...actual.pixels.map((value, at) => Math.abs(value - expected.pixels[at]!)))).toBeLessThanOrEqual(tolerance);
    }
  }
});

test("a broken orientation is ignored", async () => {
  const png = await source().png().toBuffer();
  for (const orientation of [0, 9]) expect([admit(tagged("image/png", png, orientation)).width]).toEqual([16]);
});
