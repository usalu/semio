import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./stream-download-stop.json" with { type: "json" };

test("startup downloads forward abort through the basic controller API", async () => {
  const script = await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8");
  class BasicController {
    private readonly controller = new AbortController();
    readonly signal = {
      get aborted() { return this.original.aborted; },
      get reason() { return this.original.reason; },
      original: this.controller.signal,
      addEventListener: this.controller.signal.addEventListener.bind(this.controller.signal),
      removeEventListener: this.controller.signal.removeEventListener.bind(this.controller.signal),
    };
    abort(reason?: unknown) { this.controller.abort(reason); }
  }
  const bytes = Uint8Array.from(fixture.bytes);
  const started = Promise.withResolvers<void>();
  const user = new BasicController();
  const stopped = new Error(fixture.reason);
  const fill = new Script(script.replace(/^export /mu, "") + "\nfillReleaseV1;").runInNewContext({
    AbortController: BasicController, DOMException, crypto, URL, Uint8Array, Blob, Response, setTimeout, clearTimeout,
  });
  const result = fill({ files: [{ path: "core.wasm", bytes: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") }] }, {
    store: { match: async () => undefined, put: async () => { throw new Error("cancelled file was cached"); } },
    base: new URL("https://draw.example/"),
    signal: user.signal,
    fetchFile: (_url: string, init: { signal: AbortSignal }) => new Promise((_resolve, reject) => {
      init.signal.addEventListener("abort", () => reject(init.signal.reason), { once: true });
      started.resolve();
    }),
  }).then(() => null, (error: unknown) => error);
  const activity = await Promise.race([started.promise.then(() => "downloading"), result]);
  try {
    assert.equal(activity, "downloading");
    user.abort(stopped);
    assert.equal(await result, stopped);
  } finally { user.abort(stopped); await result; }
});
