/** 🚚️ Runs the generated worker core route through the native packer's actual fetch installer. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";
import { installStaticRoutesV1 } from "../../../../../🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts";
import { shardWorkerActorLoadingSource } from "../../🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts";
import fixture from "./🔣️.json";

const wasm = Uint8Array.of(0, 0x61, 0x73, 0x6d, 1, 0, 0, 0);
const compressed = Uint8Array.from(gzipSync(wasm));
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const generated = new Function(
  "self", "fetch", "BroadcastChannel", "MessageChannel",
  shardWorkerActorLoadingSource() + "\nreturn actorCoreModules('actor', 1n);",
) as (scope: object, fetch: typeof globalThis.fetch, noBroadcast: undefined, noChannel: undefined) => (url: string) => Promise<WebAssembly.Module>;

for (const row of fixture.cases) {
  test(row.name, async () => {
    const root = row.versioned ? fixture.release : "";
    const worker = new URL(root + "/plugin-modules/shard/worker.js", fixture.base);
    const corePath = root + "/plugin-modules/cad/model.core.wasm" + (row.gzip ? ".gz.bin" : "");
    const manifestPath = root + "/🧾️packed.json";
    const partPath = root + "/semio-parts/" + digest(compressed) + ".gzpart";
    const addresses = {
      manifest: new URL(manifestPath, fixture.base).href,
      foreignManifest: new URL(manifestPath, fixture.alternate).href,
      core: new URL(corePath, row.crossOrigin ? fixture.alternate : fixture.base).href,
      part: new URL(partPath, fixture.base).href,
    };
    const requests: string[] = [];
    const network = async (input: RequestInfo | URL) => {
      const url = new URL(input instanceof Request ? input.url : String(input), worker).href;
      requests.push(url);
      if (url === addresses.part) return new Response(compressed.slice());
      if (url === addresses.core) return new Response((row.gzip ? compressed : wasm).slice(), { headers: { "content-type": row.gzip ? "application/gzip" : "application/wasm" } });
      return new Response(null, { status: 404 });
    };
    const scope = {
      location: worker,
      fetch: network,
      crypto: globalThis.crypto,
      postMessage() {},
    } as unknown as typeof globalThis;
    if (row.native) installStaticRoutesV1({
      version: 1,
      documentStorage: "application",
      entries: [],
      files: row.nativeOwnsCore === false ? [] : [{ path: corePath, type: "application/wasm", bytes: wasm.length, sha256: digest(wasm), parts: [{ path: partPath, bytes: compressed.length }] }],
    }, scope);
    const acquire = generated(scope, scope.fetch, undefined, undefined);
    const module = await acquire(addresses.core);
    expect(new WebAssembly.Instance(module).exports).toEqual({});
    expect(requests).toEqual(row.requests.map(name => addresses[name as keyof typeof addresses]));
  });
}
