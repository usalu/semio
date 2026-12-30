import { expect, test } from "bun:test";
import sharp from "sharp";
import { createTransformPreviewResourcesV1, encodeTransformPreviewV1 } from "../🫙️preview-resources/🟦️.ts";
import fixture from "./preview-encoding.json" with { type: "json" };

for (const stage of fixture.stages) test(`cancels preview PNG during ${stage} and releases the bitmap`, async () => {
  const started = Promise.withResolvers<void>();
  const encoding = Promise.withResolvers<Blob | null>();
  const readback = Promise.withResolvers<ArrayBuffer>();
  const controller = new AbortController();
  const bitmap = { close: () => { closed++; } } as ImageBitmap;
  const resources = createTransformPreviewResourcesV1();
  let closed = 0, reads = 0;
  const blob = { arrayBuffer() { reads++; started.resolve(); return readback.promise; } } as Blob;
  const canvas = {
    toBlob(callback: BlobCallback) {
      if (stage === "encode") { started.resolve(); void encoding.promise.then(callback); }
      else callback(blob);
    },
  };
  const pending = resources.add("selection", async () => bitmap, async () => {
    const remainder = await encodeTransformPreviewV1(canvas, controller.signal);
    return remainder ? { lifted: { width: 1, height: 1 } as HTMLCanvasElement, remainder } : null;
  });
  await started.promise;
  controller.abort();
  resources.dispose();
  const nextTurn = new Promise(resolve => setTimeout(resolve, 0, "still holding the bitmap"));
  try {
    expect(await Promise.race([pending, nextTurn])).toBe(false);
    expect(closed).toBe(1);
    expect(resources.sources.size).toBe(0);
  } finally {
    encoding.resolve(blob);
    readback.resolve(new ArrayBuffer(1));
    await pending;
  }
  expect(reads).toBe(stage === "encode" ? 0 : 1);
});

test("copies the exact PNG generated independently by Sharp", async () => {
  const { width, height, rgba } = fixture.image;
  const png = await sharp(Buffer.from(rgba), { raw: { width, height, channels: 4 } }).png().toBuffer();
  const canvas = { toBlob(callback: BlobCallback) { callback(new Blob([Uint8Array.from(png)], { type: "image/png" })); } };
  const bytes = await encodeTransformPreviewV1(canvas, new AbortController().signal);
  expect(Buffer.from(bytes!)).toEqual(png);
  expect(await sharp(Buffer.from(bytes!)).raw().toBuffer()).toEqual(Buffer.from(rgba));
});

test("a failed PNG readback settles and closes the bitmap", async () => {
  const resources = createTransformPreviewResourcesV1();
  let closed = 0;
  const failure = new Error("readback failed");
  const blob = { arrayBuffer: async () => { throw failure; } } as Blob;
  const canvas = { toBlob(callback: BlobCallback) { callback(blob); } };
  const pending = resources.add("selection", async () => ({ close: () => { closed++; } }) as ImageBitmap, async () => {
    await encodeTransformPreviewV1(canvas, new AbortController().signal);
    return null;
  });
  await expect(pending).rejects.toBe(failure);
  expect(closed).toBe(1);
  expect(resources.sources.size).toBe(0);
});
