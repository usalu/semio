// @vitest-environment node
/** 📐️ A picture above a command's limit is told with its size and scaled only when asked; the shape is checked against Ajv and
 * against the exact rational aspect of the source. */
import Ajv from "ajv";
import { expect, test, vi } from "vitest";
import sharp from "sharp";
import { fittedPictureSizeV1, oversizedPictureV1, oversizedPictureWordsV1, pictureMaximumPixelsV1 } from "../🟦️.ts";
import { statedPictureSizeV1 } from "../📄️header/🟦️.ts";
import { browserPictureCodec } from "../../📷️picture-import/🟦️.ts";
import law from "./🔣️.json" with { type: "json" };
import extents from "./📐️fit-extent.json" with { type: "json" };

for (const row of law.cases) test(row.name, async () => {
  let encoded = 0;
  const codec = async () => ({ width: row.width, height: row.height, opaque: true, close: () => {}, encode: async (width: number, height: number) => { encoded += 1; return new Uint8Array(Math.ceil((width * height) / 8)); } });
  const extension = { "image/jpeg": "jpg", "image/png": "png", "image/bmp": "bmp", "application/json": "json" }[row.type]!;
  const file = new File([""], `photo.${extension}`, { type: row.type });
  Object.defineProperty(file, "size", { value: row.bytes });
  const over = await oversizedPictureV1(file, law.limits, codec);
  expect(encoded, "nothing is scaled unasked").toBe(0);
  if (row.over === null) return expect(over).toBeUndefined();
  expect(new Ajv().validate({ type: "object", required: ["width", "height"], properties: { width: { type: "integer", minimum: 1 }, height: { type: "integer", minimum: 1 } } }, over!.fitted)).toBe(true);
  expect(over!.fitted).toEqual({ width: row.over.width, height: row.over.height });
  expect(over!.fitted.width * over!.fitted.height).toBeLessThanOrEqual(law.limits.maximumPixels);
  expect(Math.abs(over!.fitted.width - (over!.fitted.height * row.width) / row.height)).toBeLessThan(2);
  expect((await over!.scaled(new AbortController().signal))?.name).toBe(row.over.name);
  for (const locale of ["en", "de"]) expect(oversizedPictureWordsV1(over!, law.limits, locale).told).not.toMatch(/\{/u);
});

test("refuses a scaled file if even one encoded pixel exceeds the byte limit", async () => {
  const { width, height, maximumBytes, colour } = law.minimumEncoding;
  const bytes = await sharp({ create: { width, height, channels: 3, background: colour } }).png().toBuffer();
  expect(bytes.byteLength).toBeGreaterThan(maximumBytes);
  const close = vi.fn();
  const encode = vi.fn(async () => new Uint8Array(bytes));
  const file = new File([new Uint8Array(bytes)], "pixel.png", { type: "image/png" });
  const oversized = await oversizedPictureV1(file, { maximumPixels: width * height, maximumBytes }, async () => ({ width, height, close, encode, opaque: true }));
  expect(await oversized!.scaled(new AbortController().signal)).toBeUndefined();
  expect(encode).toHaveBeenCalledExactlyOnceWith(width, height, "image/png", 0.92);
  expect(close).toHaveBeenCalledTimes(2);
});

test("fitting never enlarges and never exceeds the bound", () => {
  for (const [width, height, maximum] of [[1, 1, 100], [100000, 1, 4096], [3, 100001, 7], [4097, 4096, 16777216]] as const) {
    const fitted = fittedPictureSizeV1(width, height, maximum);
    expect(fitted.width).toBeLessThanOrEqual(width);
    expect(fitted.height).toBeLessThanOrEqual(height);
    expect(fitted.width === 1 || fitted.height === 1 || fitted.width * fitted.height <= maximum).toBe(true);
  }
});

for (const row of law.bounds) test(row.name, () => {
  const args = [{ id: "pictureMaximumPixels", schema: { max: row.pixels } }, ...(row.bytesPerPixel === null ? [] : [{ id: "picturePeakBytesPerPixel", schema: { max: row.bytesPerPixel } }])];
  expect(pictureMaximumPixelsV1({ commands: [{ id: "importPngFile", args }] } as never, "importPngFile", row.device as "mobile" | "desktop")).toBe(row.expected);
});

test("offers every picture above the limit at the size the program's own fit gives it", () => {
  for (const { from, to } of extents.cases) expect(fittedPictureSizeV1(from[0]!, from[1]!, extents.fitPixels)).toEqual({ width: to[0], height: to[1] });
});

for (const row of law.preflight) test(`checks the ${row.name ?? row.format} ${row.width}×${row.height} header before full decode`, async () => {
  const alpha = row.name === "extended with alpha";
  const source = sharp({ create: { width: row.width, height: row.height, channels: alpha ? 4 : 3, background: alpha ? "#436a8340" : "#436a83" } });
  const image = row.format === "webp" ? source.webp({ lossless: row.name === "lossless" }) : source.toFormat(row.format as "png" | "jpeg");
  const encoded = await image.toBuffer();
  const { width, height } = await sharp(encoded).metadata();
  if (row.format === "webp") {
    expect(encoded.toString("ascii", 12, 16)).toBe(row.name === "lossless" ? "VP8L" : alpha ? "VP8X" : "VP8 ");
    expect(statedPictureSizeV1(new Uint8Array(encoded))).toEqual({ width, height });
    expect(statedPictureSizeV1(new Uint8Array(encoded.subarray(0, 24)))).toBeUndefined();
  }
  const file = new File([new Uint8Array(encoded)], `photo.${row.format}`, { type: `image/${row.format}` });
  const codec = vi.fn(async () => {
    const { width, height } = await sharp(encoded).metadata();
    return { width: width!, height: height!, opaque: true, close() {}, encode: async () => new Uint8Array(encoded) };
  });
  const excess = await oversizedPictureV1(file, row.limits, codec);
  expect(Boolean(excess)).toBe(row.offered);
  expect(codec).toHaveBeenCalledTimes(row.offered ? 1 : 0);
});

test("a one-byte excess names the exact byte counts and preserves the literal file name", () => {
  const { name, width, height, maximumBytes, fileBytes } = law.noticeBoundary;
  const file = new File([], name, { type: "image/png" });
  Object.defineProperty(file, "size", { value: fileBytes });
  const fitted = fittedPictureSizeV1(width, height, width * height - 1);
  const picture = { file, width, height, fitted, scaled: async () => undefined };
  for (const locale of ["en", "de"] as const) {
    const words = oversizedPictureWordsV1(picture, { maximumPixels: width * height, maximumBytes }, locale);
    const bytes = new Intl.NumberFormat(locale, { style: "unit", unit: "byte", unitDisplay: "long" });
    expect(words.told).toContain(name);
    expect(words.told).toContain(bytes.format(fileBytes));
    expect(words.told).toContain(bytes.format(maximumBytes));
  }
});

for (const row of law.browserExtent) test(`reads oversized ${row.format} ${row.width}×${row.height} EXIF ${row.orientation} with ${row.bounded ? "a bounded probe" : "one exact decode"}`, async () => {
  const format = row.format as "png" | "jpeg" | "webp";
  const bytes = await sharp({ create: { width: row.width, height: row.height, channels: 3, background: "#436a83" } })
    .withMetadata({ orientation: row.orientation }).toFormat(format).toBuffer();
  const upright = (await sharp(bytes).metadata()).autoOrient;
  const close = vi.fn();
  const decode = vi.fn(async (_file: Blob, options: ImageBitmapOptions) => {
    const source = options.imageOrientation === "none" ? row : upright;
    const width = options.resizeWidth ?? source.width;
    const height = options.resizeHeight ?? Math.round(source.height * width / source.width);
    return { width, height, close };
  });
  vi.stubGlobal("createImageBitmap", decode);
  try {
    const file = new File([new Uint8Array(bytes)], `photo.${format}`, { type: `image/${format}` });
    const offer = await oversizedPictureV1(file, { maximumPixels: 10_000, maximumBytes: file.size }, browserPictureCodec);
    expect([offer?.width, offer?.height]).toEqual([upright.width, upright.height]);
    expect(decode).toHaveBeenCalledTimes(1);
    const resizeWidth = decode.mock.calls[0]?.[1].resizeWidth;
    if (row.bounded) {
      expect(resizeWidth).toBeGreaterThan(0);
      expect(resizeWidth).toBeLessThanOrEqual(128);
    } else expect(resizeWidth).toBeUndefined();
    expect(close).toHaveBeenCalledTimes(1);
  } finally { vi.unstubAllGlobals(); }
});
