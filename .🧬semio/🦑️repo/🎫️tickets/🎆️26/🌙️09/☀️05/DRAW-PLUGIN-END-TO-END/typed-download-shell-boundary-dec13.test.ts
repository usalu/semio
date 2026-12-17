import { expect, test } from "bun:test";
import { applyDownloadTypedOperationEffect, retireDroppedTypedDownloads, setSink } from "./handler.ts";
import { wireEffectToFriendly } from "./wire.ts";
import { SEGMENTED_DOWNLOAD_CONTRACT } from "./contract.ts";

const origin = Object.freeze({ receiver: 7, operation: 0xffffffffffffffffn, generation: 42n, sequence: 3, attempt: 9 });
const request = (port: unknown) => ({ tag: "download-typed-operation", val: { filename: "drawing.svg", mimeType: "image/svg+xml", encoding: "identity", origin, port } });
const effectOwner = {};
const segmentedDownloadAbortRef = { current: new AbortController() };

test("the captured port crosses friendly conversion and streams through the Shell sink", async () => {
  const events: unknown[] = [];
  let reads = 0;
  const port = {
    read: async (actual: typeof origin) => {
      events.push(actual);
      return reads++ === 0 ? { tag: "chunk", val: new Uint8Array([9, 8, 7]) } : { tag: "complete" };
    },
    retire: async () => { throw new Error("retire was unexpected"); },
    drive: async () => { events.push("drive"); },
  };
  setSink(async () => ({
    write: async bytes => { events.push(Array.from(bytes)); },
    close: async () => { events.push("close"); },
    abort: async () => { throw new Error("abort was unexpected"); },
  }));
  const effect = wireEffectToFriendly(request(port));
  expect(effect?.downloadTypedOperation.port).toBe(port);
  await applyDownloadTypedOperationEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner: () => true, effect: effect!, effectOwner });
  expect(events).toEqual([origin, [9, 8, 7], origin, "drive", "close"]);
  expect(() => wireEffectToFriendly(request({}))).toThrow("typed-download-host-port-invalid");
});

test("a stale presentation retires the captured output without fetching a byte or opening a sink", async () => {
  const events: unknown[] = [];
  const port = {
    read: async () => { throw new Error("read was unexpected"); },
    retire: async (actual: typeof origin) => { events.push(actual); return "accepted"; },
    drive: async () => { events.push("drive"); },
  };
  setSink(async () => { throw new Error("sink was unexpected"); });
  const effect = wireEffectToFriendly(request(port));
  await expect(applyDownloadTypedOperationEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner: () => false, effect: effect!, effectOwner })).rejects.toThrow("typed-download-owner-retired");
  expect(events).toEqual([origin, "drive"]);
});

test("a dropped effect suffix retires only its exact retained port", async () => {
  const events: unknown[] = [];
  const port = {
    read: async () => { throw new Error("read was unexpected"); },
    retire: async (actual: typeof origin) => { events.push(actual); return "accepted"; },
    drive: async () => { events.push("drive"); },
  };
  const skipped = { ...port, retire: async () => { throw new Error("prior effect was retired"); } };
  await retireDroppedTypedDownloads([wireEffectToFriendly(request(skipped))!, "requestSync", wireEffectToFriendly(request(port))!], 1);
  expect(events).toEqual([origin, "drive"]);
});

test("a maximum-size typed export keeps one page in flight and preserves every byte", async () => {
  const { chunkBytes, maximumOutstandingChunks, maximumTotalBytes } = SEGMENTED_DOWNLOAD_CONTRACT;
  const digest = new Bun.CryptoHasher("sha256");
  let reads = 0, writes = 0, bytes = 0, drives = 0;
  let closed = false;
  const port = {
    read: async (actual: typeof origin) => {
      if (actual.operation !== origin.operation || reads !== writes) throw new Error("read escaped the sink backpressure");
      if (reads === maximumOutstandingChunks) return { tag: "complete" };
      const page = new Uint8Array(chunkBytes);
      new DataView(page.buffer).setUint32(0, reads++, false);
      return { tag: "chunk", val: page };
    },
    retire: async () => { throw new Error("retire was unexpected"); },
    drive: async () => { drives += 1; },
  };
  setSink(async () => ({
    write: async page => {
      if (page.byteLength > chunkBytes || reads !== writes + 1) throw new Error("sink received an unbounded page");
      await Promise.resolve();
      digest.update(page);
      bytes += page.byteLength;
      writes += 1;
    },
    close: async () => { closed = true; },
    abort: async () => { throw new Error("abort was unexpected"); },
  }));
  const effect = wireEffectToFriendly(request(port));
  await applyDownloadTypedOperationEffect({ segmentedDownloadAbortRef, isCurrentEffectOwner: () => true, effect: effect!, effectOwner });
  expect([reads, writes, bytes, drives, closed]).toEqual([maximumOutstandingChunks, maximumOutstandingChunks, maximumTotalBytes, 1, true]);
  expect(digest.digest("hex")).toBe("e1e17feeb050aa0508b6899bb579ef01cb5f780b56fea142368cd38759cb993c");
});
