/** 🧪️ EXIF orientation against the shared cases, with `sharp` (libvips) as the independent reader and rotator. */
import { expect, test } from "bun:test";
import sharp from "sharp";
import { encodedOrientation, orientedSize, orientedSource, tiffOrientation, type Orientation } from "../🟦️.ts";
import law from "./🧫️fixtures/🔣️.json";
import shared from "../../📥️decode/🧪️tests/🧫️fixtures/🧭️orientation/🔣️.json";

const [width, height] = law.stored as [number, number];
const bytesOf = (hex: string) => Uint8Array.from(hex.match(/../g) ?? [], pair => Number.parseInt(pair, 16));
const tiff = (orientation: number) => Uint8Array.from([0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
const crc = (bytes: Uint8Array) => {
  let value = 0xffffffff;
  for (const byte of bytes) { value ^= byte; for (let bit = 0; bit < 8; bit++) value = value & 1 ? (value >>> 1) ^ 0xedb88320 : value >>> 1; }
  return ~value >>> 0;
};
const word = (value: number, length: 2 | 4) => Uint8Array.from({ length }, (_, at) => value >>> (8 * (length - 1 - at)) & 255);
const joined = (...parts: Uint8Array[]) => Uint8Array.from(parts.flatMap(part => [...part]));
const taggedPng = (png: Uint8Array, orientation: number) => {
  const body = joined(new TextEncoder().encode("eXIf"), tiff(orientation));
  return joined(png.subarray(0, 33), word(body.length - 4, 4), body, word(crc(body), 4), png.subarray(33));
};
const taggedJpeg = (jpeg: Uint8Array, orientation: number) => {
  const body = joined(new TextEncoder().encode("Exif\0\0"), tiff(orientation));
  return joined(jpeg.subarray(0, 2), Uint8Array.from([0xff, 0xe1]), word(body.length + 2, 2), body, jpeg.subarray(2));
};
const stored = Uint8Array.from({ length: width * height * 4 }, (_, at) => at % 4 === 3 ? 255 : (at >> 2) * 40 + 10);
const source = () => sharp(stored, { raw: { width, height, channels: 4 } });
const rgba = async (input: Uint8Array, turn: boolean) => {
  const image = sharp(input);
  const { data, info } = await (turn ? image.autoOrient() : image).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { width: info.width, height: info.height, pixels: [...data] };
};
const upright = (image: { width: number; height: number; pixels: number[] }, orientation: Orientation) => {
  const [across, down] = orientedSize(image.width, image.height, orientation);
  const pixels: number[] = [];
  for (let y = 0; y < down; y++) for (let x = 0; x < across; x++) {
    const [sourceX, sourceY] = orientedSource(image.width, image.height, orientation, x, y);
    const at = (sourceY * image.width + sourceX) * 4;
    pixels.push(...image.pixels.slice(at, at + 4));
  }
  return { width: across, height: down, pixels };
};

test("all eight orientations move the shared pixels", () => {
  for (const row of law.oriented) {
    const orientation = row.exif as Orientation;
    expect(orientedSize(width, height, orientation)).toEqual(row.size as [number, number]);
    const [across] = row.size as [number, number];
    expect(row.sources.map((_, at) => { const [x, y] = orientedSource(width, height, orientation, at % across, Math.floor(at / across)); return y * width + x; })).toEqual(row.sources);
  }
  for (const row of shared.apply) expect(upright(row, row.exif as Orientation)).toEqual(row.expected);
});

test("JPEG and PNG declarations read and turn as sharp does", async () => {
  const png = new Uint8Array(await source().png().toBuffer());
  const jpeg = new Uint8Array(await source().flatten().jpeg().toBuffer());
  for (const row of law.oriented) {
    for (const input of [taggedPng(png, row.exif), taggedJpeg(jpeg, row.exif)]) {
      expect((await sharp(input).metadata()).orientation).toBe(row.exif);
      expect(encodedOrientation(input)).toBe(row.exif as Orientation);
      expect(upright(await rgba(input, false), row.exif as Orientation)).toEqual(await rgba(input, true));
    }
  }
});

test("broken declarations are orientation 1, never an error", () => {
  for (const row of shared.tiff) expect(tiffOrientation(bytesOf(row.hex))).toBe(row.expected as Orientation | null);
  for (const row of law.broken) expect(encodedOrientation(bytesOf(row.hex + ((row as { tail?: string }).tail ?? "")))).toBe(1);
  const whole = taggedJpeg(Uint8Array.from([0xff, 0xd8, 0xff, 0xd9]), 6);
  for (let length = 0; length < 30; length++) expect(encodedOrientation(whole.subarray(0, length))).toBe(1);
});
