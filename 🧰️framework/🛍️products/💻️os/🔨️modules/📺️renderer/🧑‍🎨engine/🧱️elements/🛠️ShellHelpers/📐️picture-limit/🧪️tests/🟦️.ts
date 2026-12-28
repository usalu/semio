// @vitest-environment node
/** 📐️ A picture above a command's limit is told with its size and scaled only when asked; the shape is checked against Ajv and
 * against the exact rational aspect of the source. */
import Ajv from "ajv";
import { expect, test, vi } from "vitest";
import sharp from "sharp";
import { fittedPictureSizeV1, oversizedPictureV1, oversizedPictureWordsV1, pictureMaximumPixelsV1 } from "../🟦️.ts";
import { statedPictureSizeV1 } from "../📄️header/🟦️.ts";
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
  expect((await over!.scaled(new AbortController().signal)).name).toBe(row.over.name);
  for (const locale of ["en", "de"]) expect(oversizedPictureWordsV1(over!, law.limits, locale).told).not.toMatch(/\{/u);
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
