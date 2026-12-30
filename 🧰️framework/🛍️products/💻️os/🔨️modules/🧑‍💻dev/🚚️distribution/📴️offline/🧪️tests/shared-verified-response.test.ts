import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./shared-verified-response.json" with { type: "json" };

test("verified release bodies share one immutable snapshot across independent readers", async () => {
  const script = await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8");
  const payload = new Uint8Array(fixture.data.length * fixture.repeat);
  for (let offset = 0; offset < payload.length; offset += fixture.data.length) payload.set(fixture.data, offset);
  const digest = createHash("sha256").update(payload).digest("hex");
  let snapshots = 0;
  const bodies: (BodyInit | null | undefined)[] = [];
  class AssetBlob extends Blob {
    constructor(parts: BlobPart[]) {
      super(parts);
      snapshots++;
    }
  }
  class AssetResponse extends Response {
    constructor(body?: BodyInit | null, init?: ResponseInit) {
      super(body, init);
      bodies.push(body);
    }
  }
  const fill = new Script(script.replace("export async function", "async function") + "\nfillReleaseV1;").runInNewContext({
    Blob: AssetBlob, Response: AssetResponse, URL, Uint8Array, AbortController, setTimeout, clearTimeout, crypto,
  });
  const readers: Response[] = [];
  await fill({ files: [{ path: fixture.path, bytes: payload.byteLength, sha256: digest }] }, {
    store: { match: async () => undefined, put: async (_: string, response: Response) => { readers.push(response); } },
    base: new URL("https://draw.example/"),
    fetchFile: async () => new Response(payload),
    onVerified: (_: unknown, response: () => Response) => {
      for (let reader = 1; reader < fixture.readers; reader++) readers.push(response());
    },
  });
  assert.equal(snapshots, 1);
  assert.equal(bodies.length, fixture.readers);
  assert.ok(bodies.every(body => body === bodies[0] && body instanceof AssetBlob));
  assert.equal(readers.length, fixture.readers);
  assert.equal(readers[0]!.headers.get("content-type"), "application/wasm");
  const mutable = new Uint8Array(await readers[0]!.arrayBuffer());
  mutable.fill(1);
  for (const response of readers.slice(1)) {
    assert.equal(createHash("sha256").update(new Uint8Array(await response.arrayBuffer())).digest("hex"), digest);
  }
});

for (const aborted of [false, true]) test(`an unused cache hit releases its body (aborted: ${aborted})`, async () => {
  const script = await readFile(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8");
  const fill = new Script(script.replace("export async function", "async function") + "\nfillReleaseV1;").runInNewContext({
    Blob, Response, URL, Uint8Array, AbortController, setTimeout, clearTimeout, crypto,
  });
  const control = new AbortController();
  const reason = new Error("Stopped while the cache lookup was pending");
  let releases = 0, fetches = 0, stored = 0;
  const response = new Response(new ReadableStream({ cancel: () => { releases++; } }));
  const fillTask = fill({ files: [{ path: fixture.path, bytes: 1, sha256: "f".repeat(64) }] }, {
    store: {
      match: async () => {
        if (aborted) control.abort(reason);
        return response;
      },
      put: async () => { stored++; },
    },
    base: new URL("https://draw.example/"),
    signal: control.signal,
    fetchFile: async () => { fetches++; throw new Error("Cache hit must not fetch"); },
  });
  if (aborted) await assert.rejects(fillTask, reason);
  else await fillTask;
  assert.equal(fetches, 0);
  assert.equal(stored, 0);
  assert.equal(releases, 1);
});
