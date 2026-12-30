import { expect, test } from "bun:test";
import sharp from "sharp";
import { readStatedPictureSizeV1, statedPictureSizeV1 } from "../🟦️.ts";
import fixture from "./picture-size.json";

for (const row of fixture.raster) {
  test(`matches independent codec metadata for ${row.codec}`, async () => {
    const source = sharp({ create: { width: row.width, height: row.height, channels: 3, background: "blue" } });
    const data = await (row.codec === "png" ? source.png() : row.codec === "gif" ? source.gif() : source.jpeg({ progressive: row.codec === "progressive-jpeg" })).toBuffer();
    const { width, height } = await sharp(data).metadata();
    expect({ width, height }).toEqual({ width: row.width, height: row.height });
    expect(await readStatedPictureSizeV1(new File([data], "fixture", { type: row.type }))).toEqual({ width, height });
    const spoofed = row.type === "image/png" ? "image/jpeg" : "image/png";
    expect(await readStatedPictureSizeV1(new Blob([data], { type: spoofed }))).toEqual({ width, height });
  });
}

test("recognizes the top-down BMP dimensions from the independent encoder", async () => {
  const { width, height, bytes } = fixture.bmp;
  expect(await readStatedPictureSizeV1(new Blob([Uint8Array.from(bytes)]))).toEqual({ width, height });
});

test("rejects malformed WebP framing and codec headers", async () => {
  for (const lossless of [false, true]) {
    const bytes = await sharp({ create: { width: 19, height: 11, channels: 3, background: "blue" } }).webp({ lossless }).toBuffer();
    expect(await readStatedPictureSizeV1(new Blob([bytes]))).toEqual({ width: 19, height: 11 });
    const shortRiff = Buffer.from(bytes); shortRiff.writeUInt32LE(12, 4);
    expect(statedPictureSizeV1(shortRiff)).toBeUndefined();
    const badSignature = Buffer.from(bytes); badSignature[lossless ? 20 : 23] ^= 0xff;
    expect(statedPictureSizeV1(badSignature)).toBeUndefined();
    const truncated = Buffer.from(bytes); truncated.writeUInt32LE(bytes.length + 100, 4);
    expect(await readStatedPictureSizeV1(new Blob([truncated]))).toBeUndefined();
  }
});

test("refuses truncated, corrupt and post-scan frame headers", async () => {
  for (const row of fixture.unknown) {
    expect(await readStatedPictureSizeV1(new Blob([Uint8Array.from(row.bytes)], { type: row.type }))).toBeUndefined();
  }
});

test("copies at most the codec header allowance from arbitrarily large blobs", async () => {
  class ObservedBlob extends Blob {
    slices: Array<[number | undefined, number | undefined]> = [];
    override slice(start?: number, end?: number, type?: string): Blob {
      this.slices.push([start, end]);
      return super.slice(start, end, type);
    }
  }
  for (const [type, bound] of [["image/png", fixture.limits.pngBytes], ["image/jpeg", fixture.limits.jpegBytes]] as const) {
    const bytes = new Uint8Array(bound * 2);
    if (type === "image/jpeg") bytes.set([255, 216]);
    const blob = new ObservedBlob([bytes], { type });
    expect(await readStatedPictureSizeV1(blob)).toBeUndefined();
    const fixed = fixture.limits.pngBytes;
    expect(blob.slices).toEqual(type === "image/jpeg" ? [[0, fixed], [fixed, bound]] : [[0, fixed]]);
  }
});

test("a real JPEG retains its dimensions across metadata segments but the fast path stops at its budget", async () => {
  const data = await sharp({ create: { width: 7, height: 3, channels: 3, background: "red" } }).jpeg().toBuffer();
  const app = new Uint8Array(65_537);
  app.set([255, 226, 255, 255]);
  const image = (count: number) => new Blob([data.subarray(0, 2), ...Array.from({ length: count }, () => app), data.subarray(2)], { type: "image/jpeg" });
  expect(await readStatedPictureSizeV1(image(3))).toEqual({ width: 7, height: 3 });
  const oversizedHeader = image(4);
  const bytes = Buffer.from(await oversizedHeader.arrayBuffer());
  const { width, height } = await sharp(bytes).metadata();
  expect({ width, height }).toEqual({ width: 7, height: 3 });
  expect(await readStatedPictureSizeV1(oversizedHeader)).toBeUndefined();
});
