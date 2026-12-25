import { describe, expect, test } from "bun:test";
import sharp from "sharp";
import { firstFittingV1, jpegSegmentsV1, opaqueV1, photographSizeV1, withCameraRecordsV1 } from "./🟦️.ts";

const raster = (width: number, height: number, channels: 3 | 4 = 3) => sharp({ create: { width, height, channels, background: { r: 90, g: 120, b: 40, alpha: 1 } } });
const records = { IFD0: { Make: "semio", Model: "Oracle" }, IFD2: { FocalLength: "26/5", FocalLengthIn35mmFilm: "26" } };

describe("still preparation", () => {
  test("a scaled photo keeps the camera records and the orientation that sharp reads from the original", async () => {
    const original = new Uint8Array(await raster(400, 300).withExif(records).withMetadata({ orientation: 6, exif: records }).jpeg().toBuffer());
    const scaled = new Uint8Array(await raster(200, 150).jpeg().toBuffer());
    const whole = withCameraRecordsV1(original, scaled);
    const [before, after] = [await sharp(original).metadata(), await sharp(whole).metadata()];
    expect([after.width, after.height, after.orientation]).toEqual([200, 150, 6]);
    expect(after.exif).toEqual(before.exif!);
    expect((await sharp(whole).raw().toBuffer()).equals(await sharp(scaled).raw().toBuffer())).toBe(true);
  });
  test("only photographs may be scaled: the size of 8-bit opaque pictures is read, data pictures answer nothing", async () => {
    expect(photographSizeV1(new Uint8Array(await raster(640, 480).jpeg().toBuffer()), "IMG_1.jpg")).toEqual({ width: 640, height: 480, alpha: false });
    expect(photographSizeV1(new Uint8Array(await raster(640, 480).jpeg({ progressive: true }).toBuffer()), "IMG_1.jpg")).toEqual({ width: 640, height: 480, alpha: false });
    expect(photographSizeV1(new Uint8Array(await raster(64, 48).png().toBuffer()), "a.png")).toEqual({ width: 64, height: 48, alpha: false });
    expect(photographSizeV1(new Uint8Array(await raster(64, 48, 4).png().toBuffer()), "a.png")).toEqual({ width: 64, height: 48, alpha: true });
    expect([opaqueV1(new Uint8ClampedArray([1, 2, 3, 255])), opaqueV1(new Uint8ClampedArray([1, 2, 3, 255, 1, 2, 3, 254]))]).toEqual([true, false]);
    expect(photographSizeV1(new Uint8Array(await sharp({ create: { width: 64, height: 48, channels: 3, background: "gray" } }).toColourspace("rgb16").png().toBuffer()), "a.png")).toBeNull();
    for (const name of ["a.mask.png", "a_mask.png", "depth/a.png", "a_depth.png"]) expect(photographSizeV1(new Uint8Array(await raster(64, 48).png().toBuffer()), name)).toBeNull();
    expect(photographSizeV1(new TextEncoder().encode("PF\n64 48\n-1.0\n"), "a.pfm")).toBeNull();
  });
  test("the best quality that fits is kept, the last one when none fits", async () => {
    const asked: number[] = [];
    const encode = (base: number) => async (quality: number) => { asked.push(quality); return { size: Math.round(base * quality) }; };
    expect((await firstFittingV1([0.9, 0.7, 0.5], encode(1_200_000)))?.size).toBe(840_000);
    expect(asked).toEqual([0.9, 0.7]);
    expect((await firstFittingV1([0.9, 0.5], encode(9_000_000)))?.size).toBe(4_500_000);
  });
  test("damaged files end the segment walk", () => {
    expect([...jpegSegmentsV1(new Uint8Array([0xff, 0xd8, 0xff, 0xe1, 0xff, 0xff, 1]))]).toEqual([]);
    expect(photographSizeV1(new Uint8Array([0xff, 0xd8]), "a.jpg")).toBeNull();
  });
});
