import { Blob, File } from "node:buffer";
import { afterEach, expect, test, vi } from "vitest";
import { decodePendingPictureV1 } from "./🟦️.ts";
import { DatabaseSync } from "node:sqlite";
import budget from "./🧪️tests/source-budget.json";
import sizing from "./🧪️tests/bitmap-sizing.json";
import sharp from "sharp";

afterEach(() => vi.unstubAllGlobals());
function pngHeader(width: number, height: number): Uint8Array<ArrayBuffer> {
  const head = new Uint8Array(33);
  const view = new DataView(head.buffer);
  for (const [at, value] of [[0, 0x89504e47], [4, 0x0d0a1a0a], [8, 13], [12, 0x49484452], [16, width], [20, height]]) view.setUint32(at!, value!);
  return head;
}

test.each([[4000, 3000, 1024], [3000, 4000, 768], [200, 100, undefined]])("bounds either orientation of %i by %i", async (width, height, expected) => {
  const head = pngHeader(width, height);
  const file = new File([head], "photo.png", { type: "image/png" });
  const decode = vi.fn(async () => ({ width: expected ?? width, height: expected ?? height, close() {} }));
  vi.stubGlobal("createImageBitmap", decode);
  await decodePendingPictureV1(file, () => true);
  expect(decode).toHaveBeenCalledWith(file, expected === undefined ? undefined : { resizeWidth: expected, resizeQuality: "medium" });
});

test.each(budget.cases)("admits only a bounded source for $width × $height", async ({ width, height }) => {
  const head = pngHeader(width, height);
  const decode = vi.fn(async () => ({ width: 256, height: 256, close() {} }));
  vi.stubGlobal("createImageBitmap", decode);
  using oracle = new DatabaseSync(":memory:");
  const { allowed } = oracle.prepare("select ? * ? <= ? as allowed").get(width, height, budget.maximumPixels) as { allowed: number };
  const result = await decodePendingPictureV1(new File([head], "preview.png", { type: "image/png" }), () => true);
  expect(decode).toHaveBeenCalledTimes(allowed);
  expect(result !== undefined).toBe(Boolean(allowed));
});

test("closes a browser bitmap that exceeds the advertised preview dimensions", async () => {
  const close = vi.fn();
  const decode = vi.fn(async () => ({ width: 1025, height: 128, close }));
  vi.stubGlobal("createImageBitmap", decode);
  const file = new File([pngHeader(2048, 256)], "preview.png", { type: "image/png" });
  expect(await decodePendingPictureV1(file, () => true)).toBeUndefined();
  expect(decode).toHaveBeenCalledOnce();
  expect(close).toHaveBeenCalledOnce();
});

test("bounds simultaneous preview sources and returns capacity after a failed decode", async () => {
  const { held, candidates } = budget.overlapping;
  const makeFile = ({ width, height }: typeof held) => new File([pngHeader(width, height)], "preview.png", { type: "image/png" });
  const heldFile = makeFile(held);
  const started = Promise.withResolvers<void>();
  const pending = Promise.withResolvers<{ width: number; height: number; close(): void }>();
  const bitmap = { width: 256, height: 256, close() {} };
  const decode = vi.fn(async (file: Blob) => {
    if (file !== heldFile) return bitmap;
    started.resolve();
    return pending.promise;
  });
  vi.stubGlobal("createImageBitmap", decode);
  using oracle = new DatabaseSync(":memory:");
  const available = oracle.prepare("select ? * ? + ? * ? <= ? as allowed");
  const inFlight = decodePendingPictureV1(heldFile, () => true);
  await started.promise;
  try {
    for (const candidate of candidates) {
      const file = makeFile(candidate);
      const { allowed } = available.get(held.width, held.height, candidate.width, candidate.height, budget.maximumPixels) as { allowed: number };
      expect(Boolean(await decodePendingPictureV1(file, () => true))).toBe(Boolean(allowed));
      expect(decode.mock.calls.some(([source]) => source === file)).toBe(Boolean(allowed));
    }
  } finally {
    pending.reject(Error("decode failed"));
    await expect(inFlight).rejects.toThrow("decode failed");
  }
  expect(await decodePendingPictureV1(makeFile(candidates[0]!), () => true)).toBeDefined();
});

async function observedJpeg() {
  const row = sizing.cases.find(entry => entry.id === sizing.headerIO.jpeg)!;
  const bytes = await sharp({ create: { width: row.width, height: row.height, channels: 3, background: "#2160c0" } })
    .withMetadata({ orientation: row.orientation }).jpeg().toBuffer();
  const file = new File([new Uint8Array(bytes)], "photo.jpg", { type: sizing.headerIO.payloadMediaType });
  return { file, slice: vi.spyOn(file, "slice"), row };
}

test("reads JPEG dimensions and orientation from one bounded header", async () => {
  const { file, slice, row } = await observedJpeg();
  const bitmap = { width: row.preview[0], height: row.preview[1], close: vi.fn() };
  const decode = vi.fn(async () => bitmap);
  vi.stubGlobal("createImageBitmap", decode);
  const result = await decodePendingPictureV1(file, () => true);
  expect([result?.width, result?.height]).toEqual(row.upright);
  expect(decode).toHaveBeenCalledOnce();
  expect(slice.mock.calls).toEqual([[0, sizing.headerIO.fixedPrefixBytes], [sizing.headerIO.fixedPrefixBytes, file.size]]);
});

test("retires the JPEG header read when ownership changes after the prefix", async () => {
  const { file, slice } = await observedJpeg();
  let current = true;
  const prefix = Blob.prototype.slice.call(file, 0, sizing.headerIO.fixedPrefixBytes);
  const readPrefix = prefix.arrayBuffer.bind(prefix);
  vi.spyOn(prefix, "arrayBuffer").mockImplementation(async () => {
    const bytes = await readPrefix();
    current = false;
    return bytes;
  });
  slice.mockImplementationOnce(() => prefix);
  const decode = vi.fn();
  vi.stubGlobal("createImageBitmap", decode);
  expect(await decodePendingPictureV1(file, () => current)).toBeUndefined();
  expect(slice.mock.calls).toEqual([[0, sizing.headerIO.fixedPrefixBytes]]);
  expect(decode).not.toHaveBeenCalled();
});
