/** 📎️ The file answer protocol over `🧫️input-constraints`: bound, chunking, media type, progress and cancel, with Node's
 * `Buffer` as the independent base64 oracle. */
import { describe, expect, it } from "bun:test";
import { importChunkWithIntegerCarriers } from "@semio-tech/framework";
import fixture from "../../../../../../../../../🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧫️input-constraints/🔣️.json" with { type: "json" };
import { FILE_ANSWER_CLEAR_V1, FILE_ANSWER_QUANTUM_BYTES, fileAnswerMaximumBytesV1, sendFileAnswerV1, type FileAnswerArgumentsV1 } from "../../📎️file-answer/🟦️.ts";

const bytesOf = (size: number): Uint8Array<ArrayBuffer> => Uint8Array.from({ length: size }, (_, index) => index % 251);
/** 🫧️ A blob of the realm whose `FileReader` reads it: the DOM preload's when there is one. */
const BlobOfRealm: typeof Blob = (globalThis as { readonly window?: { readonly Blob: typeof Blob } }).window?.Blob ?? Blob;
const fileOf = (name: string, type: string, bytes: Uint8Array<ArrayBuffer>) => Object.assign(new BlobOfRealm([bytes], { type }), { name });

async function send(file: Blob & { name: string }, options: { maximumBytes?: number; signal?: AbortSignal; accept?: (chunk: number) => boolean } = {}) {
  const sent: FileAnswerArgumentsV1[] = [];
  const progress: number[] = [];
  const outcome = await sendFileAnswerV1(file, {
    maximumBytes: options.maximumBytes ?? fileAnswerMaximumBytesV1(null),
    signal: options.signal ?? new AbortController().signal,
    send: async (args) => (sent.push(args), options.accept?.(sent.length - 1) ?? true),
    progress: (completed) => void progress.push(completed)
  });
  return { outcome, sent, progress };
}

describe("file answer", () => {
  it("sends every fixture file as name, media type, size and base64 chunks that reassemble to its bytes", async () => {
    expect(FILE_ANSWER_QUANTUM_BYTES).toBe(fixture.fileAnswer.quantumBytes);
    for (const row of fixture.fileAnswer.cases) {
      const bytes = bytesOf(row.size);
      const { outcome, sent, progress } = await send(fileOf(row.name, row.type, bytes));
      expect([row.case, outcome, sent.length]).toEqual([row.case, "added", row.chunkCount]);
      sent.forEach((args, chunk) => expect(args).toMatchObject({ name: row.name, mediaType: row.mediaType, size: row.size, chunk, chunkCount: row.chunkCount }));
      expect(sent.map((args) => args.payload).join("")).toBe(Buffer.from(bytes).toString("base64"));
      expect(sent.every((args) => String(args.payload).length <= 32768)).toBe(true);
      expect(progress.at(-1)).toBe(row.size);
    }
  });

  it("refuses a file above the bound before sending anything, and never raises the bound", async () => {
    expect(await send(fileOf("big", "", bytesOf(11)), { maximumBytes: 10 })).toEqual({ outcome: "tooLarge", sent: [], progress: [] });
    expect(fileAnswerMaximumBytesV1(Number.MAX_SAFE_INTEGER)).toBe(fixture.fileAnswer.maximumBytes);
    expect(fileAnswerMaximumBytesV1(10)).toBe(10);
  });

  it("stops before the next chunk on cancel and on a refused chunk", async () => {
    const controller = new AbortController();
    const cancelled = await send(fileOf("c", "", bytesOf(60000)), { signal: controller.signal, accept: () => (controller.abort(), true) });
    expect([cancelled.outcome, cancelled.sent.length]).toEqual(["cancelled", 1]);
    const refused = await send(fileOf("c", "", bytesOf(60000)), { accept: (chunk) => chunk === 0 });
    expect([refused.outcome, refused.sent.length]).toEqual(["failed", 2]);
  });

  it("carries the size and the chunk positions to the guest as unsigned integers, and no unrelated `size`", () => {
    const carried = importChunkWithIntegerCarriers({ ...FILE_ANSWER_CLEAR_V1, size: 6 }, (value) => ["u64", value]);
    expect([carried.size, carried.chunk, carried.chunkCount]).toEqual([["u64", 6n], ["u64", 0n], ["u64", 1n]]);
    expect(importChunkWithIntegerCarriers({ payload: "", name: "a", chunk: 0, chunkCount: 1, size: 6 }, (value) => ["u64", value]).size).toBe(6);
  });

  it("removes a file with the same envelope and an empty name", () => {
    expect(FILE_ANSWER_CLEAR_V1).toEqual({ payload: "", name: "", chunk: 0, chunkCount: 1, mediaType: "", size: 0 });
  });
});
