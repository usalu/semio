import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import { fetchWantedBlobBytes } from "../🟦️.ts";

test("abort at each boundary closes the channel and never advances", async () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["phase", "expected", "channels"], properties: { phase: { enum: ["route", "hub", "stored"] }, expected: { const: "cancelled" }, channels: { type: "integer" } } } });
  expect(valid(fixture)).toBe(true);
  const originalFetch = globalThis.fetch, originalChannel = globalThis.BroadcastChannel;
  try {
    for (const row of fixture) {
      const abort = new AbortController(); let channels = 0, closed = 0, reads = 0;
      class Channel {
        onmessage: ((event: MessageEvent) => void) | null = null;
        constructor() { channels++; }
        postMessage() { if (row.phase === "stored") queueMicrotask(() => this.onmessage?.({ data: { kind: "have", hash: "hash" } } as MessageEvent)); }
        close() { closed++; }
      }
      globalThis.BroadcastChannel = Channel as never;
      globalThis.fetch = (async (_url, init) => {
        if (row.phase !== "route") return new Response(null, { status: 404 });
        return await new Promise<Response>((_, reject) => init!.signal!.addEventListener("abort", () => reject(init!.signal!.reason), { once: true }));
      }) as typeof fetch;
      const pending = fetchWantedBlobBytes("hash", async () => { reads++; return await new Promise(() => {}); }, abort.signal);
      await new Promise(resolve => setTimeout(resolve, 10)); abort.abort(new Error("cancelled"));
      await expect(pending).rejects.toThrow(row.expected);
      expect(channels).toBe(row.channels); expect(closed).toBe(row.channels); expect(reads).toBe(row.phase === "stored" ? 1 : 0);
    }
  } finally { globalThis.fetch = originalFetch; globalThis.BroadcastChannel = originalChannel; }
});

test("a verified route works without a signal", async () => {
  const original = globalThis.fetch;
  try {
    const bytes = new TextEncoder().encode("blob"), { blake3Hex } = await import("../../../../../../../../🔨️modules/🔏️hash/🟦️.ts");
    globalThis.fetch = (async () => new Response(bytes)) as typeof fetch;
    expect(await fetchWantedBlobBytes(blake3Hex(bytes), async () => undefined)).toEqual(bytes);
  } finally { globalThis.fetch = original; }
});

test("pre-aborted requests match the native abort signal oracle without touching either source", async () => {
  const abort = new AbortController(), reason = new Error("before-start"); abort.abort(reason);
  const native = AbortSignal.any([abort.signal, AbortSignal.timeout(1000)]);
  let fetches = 0, reads = 0; const original = globalThis.fetch;
  try {
    globalThis.fetch = (async () => { fetches++; throw Error("unexpected"); }) as typeof fetch;
    await expect(fetchWantedBlobBytes("hash", async () => { reads++; return undefined; }, abort.signal)).rejects.toBe(native.reason);
    expect([fetches, reads]).toEqual([0, 0]);
  } finally { globalThis.fetch = original; }
});

test("the original cross-tab fallback still works without a signal", async () => {
  const originalFetch = globalThis.fetch, originalChannel = globalThis.BroadcastChannel;
  let closed = 0;
  class Channel {
    onmessage: ((event: MessageEvent) => void) | null = null;
    postMessage() { queueMicrotask(() => this.onmessage?.({ data: { kind: "have", hash: "hash" } } as MessageEvent)); }
    close() { closed++; }
  }
  try {
    globalThis.fetch = (async () => new Response(null, { status: 404 })) as typeof fetch;
    globalThis.BroadcastChannel = Channel as never;
    const bytes = Uint8Array.of(1, 2);
    expect(await fetchWantedBlobBytes("hash", async () => bytes)).toEqual(bytes);
    expect(closed).toBe(1);
  } finally { globalThis.fetch = originalFetch; globalThis.BroadcastChannel = originalChannel; }
});

test("each wanted blob observes the fetch extent before returning verified bytes", async () => {
  const cases = (await import("./bounded-responses.json")).default;
  const { blake3 } = await import("@noble/hashes/blake3.js");
  const originalFetch = globalThis.fetch, originalChannel = globalThis.BroadcastChannel;
  try {
    globalThis.BroadcastChannel = undefined as never;
    for (const row of cases) {
      const expected = Uint8Array.from({ length: row.parts.reduce((sum, size) => sum + size, 0) }, (_, index) => index % 251);
      let offset = 0, pulls = 0;
      const body = new ReadableStream<Uint8Array>({
        pull(controller) {
          const length = row.parts[pulls++];
          if (length === undefined) controller.close();
          else {
            controller.enqueue(expected.subarray(offset, offset + length));
            offset += length;
          }
        },
      }, { highWaterMark: 0 });
      globalThis.fetch = (async () => new Response(body, {
        headers: row.declared === null ? {} : { "content-length": String(row.declared) },
      })) as typeof fetch;
      const hash = Buffer.from(blake3(expected)).toString("hex");
      const received = await fetchWantedBlobBytes(hash, async () => undefined);
      expect(received === undefined ? undefined : Buffer.from(blake3(received)).toString("hex"), row.name)
        .toEqual(row.accepted ? hash : undefined);
      if (row.declared !== null && row.declared > 65536) expect(pulls).toBe(0);
    }
  } finally { globalThis.fetch = originalFetch; globalThis.BroadcastChannel = originalChannel; }
});

test("abort retires a wanted blob with a stalled response body", async () => {
  const originalFetch = globalThis.fetch;
  const abort = new AbortController(), reason = new Error("cancelled while receiving blob");
  let receiving!: () => void;
  const active = new Promise<void>(resolve => { receiving = resolve; });
  let cancellations = 0;
  try {
    globalThis.fetch = (async () => new Response(new ReadableStream<Uint8Array>({
      pull() { receiving(); },
      cancel() { cancellations += 1; },
    }))) as typeof fetch;
    const pending = fetchWantedBlobBytes("a".repeat(64), async () => undefined, abort.signal);
    await active;
    abort.abort(reason);
    await expect(pending).rejects.toBe(reason);
    expect(cancellations).toBe(1);
  } finally { globalThis.fetch = originalFetch; }
}, 1_000);
