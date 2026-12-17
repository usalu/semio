import { expect, test } from "bun:test";
import { drainTypedDownload, TypedDownloadRetirementOwner, type TypedDownloadPort } from "./🟦️.ts";
import { admitTypedDownloadBatch, SEGMENTED_DOWNLOAD_CONTRACT } from "./contract.ts";
import fixture from "./policy.json";
import schema from "./schema.json";
import Ajv from "ajv";

test("the runtime batch bounds match the language-neutral fixture", () => {
  const ajv = new Ajv({ strict: true });
  const validate = ajv.compile(schema);
  expect(validate(fixture.contract)).toBe(true);
  expect({ ...SEGMENTED_DOWNLOAD_CONTRACT, maximumOperationId: SEGMENTED_DOWNLOAD_CONTRACT.maximumOperationId.toString() }).toEqual(fixture.contract);
  expect(validate({ ...fixture.contract, maximumBatchChunks: 17 })).toBe(false);
  const page = Uint8Array.of(7);
  expect(admitTypedDownloadBatch(Array.from({ length: 16 }, () => page))).toHaveLength(16);
  expect(() => admitTypedDownloadBatch(Array.from({ length: 17 }, () => page))).toThrow("typed-download-batch-invalid");
  expect(() => admitTypedDownloadBatch([page, undefined])).toThrow("segmented-download-chunk-type");
});

test("maximum export stays byte-exact and gated by sink backpressure across batches", async () => {
  const { chunkBytes, maximumBatchChunks, maximumOutstandingChunks, maximumTotalBytes } = SEGMENTED_DOWNLOAD_CONTRACT;
  const digest = new Bun.CryptoHasher("sha256");
  let reads = 0, produced = 0, written = 0, bytes = 0, drives = 0;
  let closed = false;
  const origin = { receiver: 7, operation: 0xffffffffffffffffn, generation: 9007199254740993n, sequence: 9, attempt: 2 };
  const port: TypedDownloadPort = {
    read: async actual => {
      reads += 1;
      if (actual.operation !== origin.operation || produced !== written) throw new Error("read escaped the sink backpressure");
      if (produced === maximumOutstandingChunks) return { tag: "complete" };
      return { tag: "chunks", val: Array.from({ length: maximumBatchChunks }, () => {
        const page = new Uint8Array(chunkBytes);
        new DataView(page.buffer).setUint32(0, produced++, false);
        return page;
      }) };
    },
    retire: async () => { throw new Error("retire was unexpected"); },
    drive: async () => { drives += 1; },
  };
  await drainTypedDownload("drawing.svg", "image/svg+xml", "identity", origin, port, new TypedDownloadRetirementOwner(), {
    sinkFactory: async () => ({
      write: async page => {
        if (page.byteLength > chunkBytes || produced - written > maximumBatchChunks) throw new Error("sink received an unbounded page");
        await Promise.resolve();
        digest.update(page);
        bytes += page.byteLength;
        written += 1;
      },
      close: async () => { closed = true; },
      abort: async () => { throw new Error("abort was unexpected"); },
    }),
  });
  expect([reads, produced, written, bytes, drives, closed]).toEqual([513, maximumOutstandingChunks, maximumOutstandingChunks, maximumTotalBytes, 1, true]);
  expect(digest.digest("hex")).toBe("e1e17feeb050aa0508b6899bb579ef01cb5f780b56fea142368cd38759cb993c");
});
