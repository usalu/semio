import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "bun:test";

const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts";
const { compileShardCore } = await import(pathToFileURL(resolve(owner)).href);
const cases = JSON.parse(await readFile(new URL("./core-cache-overlap.cases.json", import.meta.url), "utf8"));
const origin = "http://127.0.0.1:8123";
const urls = { old: origin + "/pdf.core.wasm?h=" + "a".repeat(32), new: origin + "/pdf.core.wasm?h=" + "b".repeat(32) };
const wasm = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0);
type Label = keyof typeof urls;

for (const fixture of cases) test(fixture.name, async () => {
  const values = new Map<string, Response>();
  const cache = {
    match: async (url: string) => values.get(url),
    put: async (url: string, value: Response) => { values.set(url, value); },
    keys: async () => [...values.keys()].map(url => new Request(url)),
    delete: async (key: string | Request) => values.delete(typeof key === "string" ? key : key.url),
  } as unknown as Cache;
  const waiters = { old: Promise.withResolvers<Response>(), new: Promise.withResolvers<Response>() };
  const reached = { old: Promise.withResolvers<void>(), new: Promise.withResolvers<void>() };
  const tasks = Object.fromEntries((["old","new"] as const).map(label=>[label,compileShardCore(urls[label], origin, (async () => {
    reached[label].resolve();
    return waiters[label].promise;
  }) as typeof fetch, async () => cache)])) as Record<Label, Promise<WebAssembly.Module>>;
  await Promise.all([reached.old.promise,reached.new.promise]);
  for (const label of fixture.finish as Label[]) {
    waiters[label].resolve(new Response(wasm, {headers:{"Content-Type":"application/wasm","Content-Length":String(wasm.length)}}));
    assert.ok(await tasks[label] instanceof WebAssembly.Module);
  }
  assert.deepEqual([...values.keys()], [urls[fixture.existingRetained as Label]]);
  assert.equal(values.has(urls[fixture.desiredRetained as Label]), fixture.existingRetained === fixture.desiredRetained);
});
