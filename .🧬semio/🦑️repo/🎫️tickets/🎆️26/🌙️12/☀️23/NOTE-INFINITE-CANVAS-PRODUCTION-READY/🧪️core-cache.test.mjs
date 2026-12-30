import assert from "node:assert/strict";
import { test } from "node:test";
import { compileShardCore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts";

test("a current core reload reuses successfully compiled bytes and replaces the previous revision", async () => {
  const core = "https://note.invalid/plugin.core.wasm";
  const first = `${core}?h=${"0".repeat(32)}`;
  const second = `${core}?h=${"1".repeat(32)}`;
  const responses = new Map(), requests = [];
  const cache = {
    match: async (url) => responses.get(url)?.clone(),
    put: async (url, response) => { responses.set(url, new Response(await response.arrayBuffer(), response)); },
    delete: async (url) => responses.delete(typeof url === "string" ? url : url.url),
    keys: async () => [...responses.keys()].map((url) => new Request(url)),
  };
  const fetcher = async (url) => {
    requests.push(url);
    return new Response(Uint8Array.from([0, 97, 115, 109, 1, 0, 0, 0]), {
      headers: { "Content-Type": "application/wasm", "Content-Length": "8" },
    });
  };
  assert.ok(await compileShardCore(first, "https://note.invalid", fetcher, async () => cache) instanceof WebAssembly.Module);
  assert.ok(await compileShardCore(first, "https://note.invalid", fetcher, async () => cache) instanceof WebAssembly.Module);
  assert.deepEqual(requests, [first]);
  responses.set(first, new Response("broken"));
  await compileShardCore(first, "https://note.invalid", fetcher, async () => cache);
  await compileShardCore(second, "https://note.invalid", fetcher, async () => cache);
  assert.deepEqual(requests, [first, first, second]);
  assert.deepEqual([...responses.keys()], [second]);
});

test("the renderer can load without persistent storage or a same-origin revision", async () => {
  const origin = "https://note.invalid";
  const wasm = Uint8Array.from([0, 97, 115, 109, 1, 0, 0, 0]);
  const get = async () => new Response(wasm, { headers: { "Content-Type": "application/wasm" } });
  let attempts = 0;
  const unavailable = async () => { attempts += 1; throw new Error("storage unavailable"); };
  const revision = "a".repeat(32);
  for (const url of [`${origin}/plain.wasm`, `https://other.invalid/core.wasm?h=${revision}`, `${origin}/core.wasm?h=${revision}`]) {
    assert.ok(await compileShardCore(url, origin, get, unavailable) instanceof WebAssembly.Module);
  }
  assert.equal(attempts, 1);
});
