import { expect, test } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { cachedStaticSitePartV1, readStaticSitePartV1 } from "../🛰️routes/🟦️.ts";
import { staticSitePartSizeV1 } from "../📐️policy/🟦️.ts";
import fixture from "./🧫️fixtures/part-read.json";

const payload = Uint8Array.from(fixture.chunks.flat());
const part = { path: "/semio-parts/" + bytesToHex(sha256(payload)) + ".gzpart", bytes: payload.length };
const fragments = (chunks: readonly (readonly number[])[]) => new ReadableStream<Uint8Array>({
  start(controller) { for (const chunk of chunks) { const padded = Uint8Array.from([99, ...chunk, 88]); controller.enqueue(padded.subarray(1, padded.length - 1)); } controller.close(); },
});

test("fragmented part preserves exact bytes and progress, including subarray offsets", async () => {
  const progress: number[] = [];
  const result = await readStaticSitePartV1(part, new Response(fragments(fixture.chunks)), bytes => progress.push(bytes));
  expect(new Uint8Array(await result.arrayBuffer())).toEqual(payload);
  expect(progress).toEqual(fixture.chunks.map(chunk => chunk.length));
});

test("invalid size is rejected before cache lookup or eviction", async () => {
  let matched = 0, deleted = 0;
  const cache = { match: async () => { matched++; return new Response(payload); }, delete: async () => { deleted++; return true; } } as unknown as Cache;
  for (const bytes of [...fixture.invalidSizes, NaN, Infinity]) {
    expect(staticSitePartSizeV1(bytes)).toBe(false);
    await expect(cachedStaticSitePartV1({ ...part, bytes }, cache, new AbortController().signal)).rejects.toThrow();
    await expect(readStaticSitePartV1({ ...part, bytes }, new Response(payload))).rejects.toThrow("size");
  }
  expect(staticSitePartSizeV1(fixture.boundary.min)).toBe(true);
  expect(staticSitePartSizeV1(fixture.boundary.max)).toBe(true);
  await expect(cachedStaticSitePartV1({ ...part, path: "/invalid" }, cache, new AbortController().signal)).rejects.toThrow("address");
  expect([matched, deleted]).toEqual([0, 0]);
});

test("short, oversized and corrupt parts never produce a body", async () => {
  await expect(readStaticSitePartV1(part, new Response(payload.slice(1)))).rejects.toThrow("size");
  let cancelled = false;
  const oversized = new ReadableStream<Uint8Array>({ pull(controller) { controller.enqueue(new Uint8Array(part.bytes + 1)); }, cancel() { cancelled = true; } }, { highWaterMark: 0 });
  const progress: number[] = [];
  await expect(readStaticSitePartV1(part, new Response(oversized), n => progress.push(n))).rejects.toThrow("exceeds");
  expect(cancelled).toBe(true);
  expect(progress).toEqual([]);
  const corrupt = payload.slice(); corrupt[0] = corrupt[0]! ^ 1;
  await expect(readStaticSitePartV1(part, new Response(corrupt))).rejects.toThrow("checksum");
});

test("abort during digest rejects with the original reason after verification returns", async () => {
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<ArrayBuffer>(), controller = new AbortController();
  const stopped = new DOMException("stopped", "AbortError");
  const crypto = { subtle: { digest: () => { entered.resolve(); return finish.promise; } } } as unknown as Crypto;
  const result = readStaticSitePartV1(part, new Response(payload), undefined, crypto, controller.signal);
  await entered.promise; controller.abort(stopped); finish.resolve(sha256(payload).buffer as ArrayBuffer);
  await expect(result).rejects.toBe(stopped);
});

test("digest receives the exact filled bytes before the result is exposed", async () => {
  let received: Uint8Array | undefined;
  const crypto = { subtle: { digest: async (_algorithm: string, input: ArrayBuffer) => { received = new Uint8Array(input.slice(0)); return sha256(received).buffer; } } } as unknown as Crypto;
  const result = await readStaticSitePartV1(part, new Response(fragments(fixture.chunks)), undefined, crypto);
  expect(received).toEqual(payload);
  expect(new Uint8Array(await result.arrayBuffer())).toEqual(payload);
});

test("abort after a partial chunk cancels the owned reader with its reason", async () => {
  const controller = new AbortController(), stopped = new DOMException("partial stop", "AbortError");
  let cancelled: unknown, pulls = 0;
  const body = new ReadableStream<Uint8Array>({ pull(stream) { if (pulls++ === 0) stream.enqueue(payload.subarray(0, 2)); }, cancel(reason) { cancelled = reason; } }, { highWaterMark: 0 });
  await expect(readStaticSitePartV1(part, new Response(body), () => controller.abort(stopped), globalThis.crypto, controller.signal)).rejects.toBe(stopped);
  expect(cancelled).toBe(stopped);
  expect(body.locked).toBe(false);
});

for (const { kind, overrun } of fixture.cancelCleanup) {
  test(`oversized part fails while stream cancellation cleanup is ${kind}`, async () => {
    const cleanup = Promise.withResolvers<void>();
    const cancelled = Promise.withResolvers<void>();
    const stream = new ReadableStream<Uint8Array>({
      pull(controller) { controller.enqueue(new Uint8Array(part.bytes + overrun)); },
      cancel() {
        cancelled.resolve();
        return kind === "pending" ? cleanup.promise : Promise.reject(new Error("cleanup refused"));
      },
    }, { highWaterMark: 0 });
    const result = readStaticSitePartV1(part, new Response(stream)).then(() => "verified", error => error.message);
    await cancelled.promise;
    const turn = new Promise<string>(resolve => setTimeout(() => resolve("pending"), 0));
    try {
      expect(await Promise.race([result, turn])).toContain("exceeds its declared size");
      expect(stream.locked).toBe(false);
    } finally { cleanup.resolve(); }
  });
}
