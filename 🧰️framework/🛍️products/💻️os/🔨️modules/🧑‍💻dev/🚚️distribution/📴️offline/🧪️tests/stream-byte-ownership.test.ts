import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import fixture from "./stream-byte-ownership.json" with { type: "json" };

const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

for (const { kind, chunks, repeat = 1 } of fixture) test(`caches the exact ${kind} bytes from a reused stream buffer (repeat ${repeat})`, async () => {
  const decoded = Uint8Array.from(Array.from({ length: repeat }, () => chunks.flat()).flat());
  const published = kind === "raw" ? decoded : gzipSync(decoded);
  const served = kind === "gzip" ? published : decoded;
  const file = {
    path: "core.wasm",
    bytes: published.byteLength,
    sha256: digest(published),
    ...(kind === "raw" ? {} : { content: { bytes: decoded.byteLength, sha256: digest(decoded) } }),
  };
  const shared = new Uint8Array(4);
  let offset = 0, cached: Response | undefined;
  const body = new ReadableStream<Uint8Array>({
    pull(controller) {
      if (offset >= served.byteLength) return controller.close();
      const chunk = served.subarray(offset, offset + shared.byteLength);
      shared.set(chunk);
      controller.enqueue(shared.subarray(0, chunk.byteLength));
      offset += chunk.byteLength;
    },
  }, { highWaterMark: 0 });
  const progress: number[] = [];
  await fillReleaseV1({ files: [file] }, {
    store: { match: async () => undefined, put: async (_key: string, value: Response) => { cached = value; } },
    base: new URL("https://draw.example/"),
    fetchFile: async () => new Response(body),
    progress: ({ done }: { done: number }) => progress.push(done),
  });
  assert.ok(cached);
  assert.deepEqual(new Uint8Array(await cached.arrayBuffer()), Uint8Array.from(served));
  assert.equal(progress.at(-1), published.byteLength);
});
