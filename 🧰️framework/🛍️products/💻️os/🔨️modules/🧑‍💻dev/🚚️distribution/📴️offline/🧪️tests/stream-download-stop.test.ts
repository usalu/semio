import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import fixture from "./stream-download-stop.json" with { type: "json" };

test("cancelling startup releases a stalled response body", async () => {
  const operation = new AbortController();
  const stopped = new Error(fixture.reason);
  const bytes = Uint8Array.from(fixture.bytes);
  const file = { path: "core.wasm", bytes: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") };
  let releasePull!: () => void;
  const pulling = new Promise<void>(resolve => { releasePull = resolve; });
  let stream!: ReadableStreamDefaultController<Uint8Array>;
  let cancelled: unknown, writes = 0;
  const body = new ReadableStream<Uint8Array>({
    start(controller) { stream = controller; },
    pull() { releasePull(); },
    cancel(reason) { cancelled = reason; },
  }, { highWaterMark: 0 });
  const result = fillReleaseV1({ files: [file] }, {
    store: { match: async () => undefined, put: async () => { writes++; } },
    base: new URL("https://draw.example/"),
    fetchFile: async () => new Response(body),
    signal: operation.signal,
  }).then(() => null, (error: unknown) => error);
  try {
    await pulling;
    operation.abort(stopped);
    assert.equal(await Promise.race([result, setImmediate("still reading")]), stopped);
    assert.equal(cancelled, stopped);
    assert.equal(writes, 0);
    assert.equal(body.locked, false);
  } finally {
    if (!cancelled) stream.close();
    await result;
  }
});
