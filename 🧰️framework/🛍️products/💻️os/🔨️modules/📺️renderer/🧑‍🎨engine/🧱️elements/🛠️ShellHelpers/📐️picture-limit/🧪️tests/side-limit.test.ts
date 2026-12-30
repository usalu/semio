// @vitest-environment node
import { expect, test, vi } from "vitest";
import sharp from "sharp";
import { oversizedPictureV1, oversizedPictureWordsV1 } from "../🟦️.ts";
import { browserPictureCodec } from "../../📷️picture-import/🟦️.ts";
import law from "./📏️side-limit.json" with { type: "json" };
for (const row of law.cases) test(`side bound: ${row.name}`, async () => {
  const [width, height] = row.source;
  const bytes = await sharp({ create: { width: width!, height: height!, channels: 3, background: "#24698a" } }).png().withMetadata({ orientation: row.orientation }).toBuffer();
  const metadata = await sharp(bytes).metadata();
  expect([metadata.width, metadata.height]).toEqual(row.source);
  expect([metadata.autoOrient.width, metadata.autoOrient.height]).toEqual(row.upright);
  const file = new File([new Uint8Array(bytes)], "aspect.png", { type: "image/png" });
  const close = vi.fn();
  const decode = vi.fn(async () => ({ width: row.upright[0]!, height: row.upright[1]!, opaque: true, close, encode: async (w: number, h: number) => new Uint8Array(await sharp(bytes).rotate().resize(w, h).png().toBuffer()) }));
  const inspectExtent = vi.fn(async () => ({ width: row.upright[0]!, height: row.upright[1]! }));
  const codec = Object.assign(decode, { inspectExtent });
  const offer = await oversizedPictureV1(file, { maximumPixels: law.maximumPixels, maximumBytes: law.maximumBytes }, codec);
  if (row.offer === null) { expect(offer).toBeUndefined(); expect(inspectExtent).not.toHaveBeenCalled(); expect(decode).not.toHaveBeenCalled(); return; }
  expect([offer?.width, offer?.height]).toEqual(row.upright);
  expect([offer?.fitted.width, offer?.fitted.height]).toEqual(row.offer);
  for (const locale of ["en", "de"]) expect(oversizedPictureWordsV1(offer!, { maximumPixels: law.maximumPixels, maximumBytes: law.maximumBytes }, locale).told).toContain(new Intl.NumberFormat(locale).format(16384));
  expect(inspectExtent).toHaveBeenCalledTimes(1); expect(decode).not.toHaveBeenCalled();
  const output = await offer!.scaled(new AbortController().signal);
  expect(output).toBeDefined(); expect(decode).toHaveBeenCalledTimes(1); expect(close).toHaveBeenCalledTimes(1);
  const actual = await sharp(Buffer.from(await output!.arrayBuffer())).metadata();
  expect([actual.width, actual.height]).toEqual(row.offer); expect(actual.format).toBe("png");
});

test("the existing browser extent probe stays bounded for a side-only excess", async () => {
  const bytes = await sharp({ create: { width: 17000, height: 200, channels: 3, background: "#24698a" } }).png().toBuffer();
  const file = new File([new Uint8Array(bytes)], "wide.png", { type: "image/png" });
  const close = vi.fn(), bitmap = vi.fn(async (_file: Blob, options: ImageBitmapOptions) => ({ width: options.resizeWidth!, height: 1, close }));
  vi.stubGlobal("createImageBitmap", bitmap);
  try {
    const offer = await oversizedPictureV1(file, { maximumPixels: law.maximumPixels, maximumBytes: law.maximumBytes }, browserPictureCodec);
    expect([offer?.fitted.width, offer?.fitted.height]).toEqual([16384, 192]);
    expect(bitmap).toHaveBeenCalledTimes(1); expect(bitmap.mock.calls[0]![1].resizeWidth).toBe(1); expect(close).toHaveBeenCalledTimes(1);
  } finally { vi.unstubAllGlobals(); }
});

test("the extreme aspect fallback still decodes once and closes its bitmap", async () => {
  const bytes = await sharp({ create: { width: 20000, height: 100, channels: 3, background: "#24698a" } }).png().toBuffer();
  const file = new File([new Uint8Array(bytes)], "extreme.png", { type: "image/png" });
  const close = vi.fn(), bitmap = vi.fn(async (_file: Blob, _options: ImageBitmapOptions) => ({ width: 20000, height: 100, close }));
  vi.stubGlobal("createImageBitmap", bitmap);
  try {
    const offer = await oversizedPictureV1(file, { maximumPixels: law.maximumPixels, maximumBytes: law.maximumBytes }, browserPictureCodec);
    expect([offer?.fitted.width, offer?.fitted.height]).toEqual([16384, 81]);
    expect(bitmap).toHaveBeenCalledTimes(1); expect(bitmap.mock.calls[0]![1].resizeWidth).toBeUndefined(); expect(close).toHaveBeenCalledTimes(1);
  } finally { vi.unstubAllGlobals(); }
});
