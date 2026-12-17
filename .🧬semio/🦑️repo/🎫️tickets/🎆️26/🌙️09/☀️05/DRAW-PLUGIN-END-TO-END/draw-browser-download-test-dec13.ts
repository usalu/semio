/** 🧪 Exercises the actual browser download drain and default buffered sink. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { drainSegmentedMediaExport, segmentedDownloadSinkFactory, SEGMENTED_DOWNLOAD_CONTRACT } from "./download.ts";
import fixture from "./case.json";

const marker = "semio-segmented-handle-v1:base64";
const name = "drawing.pdf";
const mime = "application/pdf";

function reader(pages: string[]) {
  const encoder = new TextEncoder();
  let index = 0;
  return async () => index === pages.length ? undefined : encoder.encode(pages[index++]);
}

test("decodes split quartets with one ordered Blob", async () => {
  for (const sample of fixture.valid) {
    const blobs: Blob[] = [];
    await drainSegmentedMediaExport(name, mime, "31", marker, reader(sample.pages), {
      sinkFactory: segmentedDownloadSinkFactory((filename, blob) => {
        expect(filename).toBe(name);
        blobs.push(blob);
      }),
    });
    expect(blobs).toHaveLength(1);
    expect(blobs[0].type).toBe(mime);
    expect(Buffer.from(await blobs[0].arrayBuffer()).toString("hex")).toBe(sample.decodedHex);
  }
});

for (const [index, sample] of fixture.invalid.entries()) {
  test(`refuses malformed terminal or embedded base64 ${index}`, async () => {
    const delivered: Blob[] = [];
    await expect(drainSegmentedMediaExport(name, mime, "32", marker, reader(sample.pages), {
      sinkFactory: segmentedDownloadSinkFactory((_, blob) => delivered.push(blob)),
    })).rejects.toThrow(sample.reason);
    expect(delivered).toHaveLength(0);
  });
}

test("cancellation during the final decoded write aborts before close", async () => {
  const sample = fixture.cancelDuringFinalWrite;
  const controller = new AbortController();
  const events: string[] = [];
  await expect(drainSegmentedMediaExport(name, mime, "33", marker, reader(sample.pages), {
    signal: controller.signal,
    sinkFactory: async () => ({
      write: async chunk => {
        events.push(`write:${chunk.byteLength}`);
        await Promise.resolve();
        controller.abort(new Error(sample.reason));
      },
      abort: async () => { events.push("abort"); },
      close: async () => { events.push("close"); },
    }),
  })).rejects.toThrow(sample.reason);
  expect(events).toEqual(sample.events);
});

test("reconstructs the retained mounted Draw PDF", async () => {
  const encoded = new Uint8Array(await Bun.file(process.env.DRAW_DOWNLOAD_WIRE!).arrayBuffer());
  const digest = process.env.DRAW_DOWNLOAD_SHA!;
  const measurements: number[] = [];
  for (let iteration = 0; iteration < 6; iteration++) {
    let calls = 0;
    const blocks: Blob[] = [];
    const start = performance.now();
    await drainSegmentedMediaExport(name, mime, "34", marker, async operation => {
      if (operation !== 34n) throw new Error("unexpected operation");
      const offset = calls++ * SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes;
      return offset < encoded.byteLength ? encoded.subarray(offset, offset + SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes) : undefined;
    }, { sinkFactory: segmentedDownloadSinkFactory((_, blob) => blocks.push(blob)) });
    measurements.push(performance.now() - start);
    expect(calls).toBe(1202);
    expect(blocks).toHaveLength(1);
    expect(blocks[0].type).toBe(mime);
    expect(blocks[0].size).toBe(3_687_893);
    const bytes = new Uint8Array(await blocks[0].arrayBuffer());
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(digest);
  }
  console.log("download-ms", JSON.stringify(measurements.slice(1).sort((a, b) => a - b)));
});
