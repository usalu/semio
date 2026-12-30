import assert from "node:assert/strict";

const source = await Bun.file(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts", import.meta.url)).text();
const start = source.indexOf("        hostIo: async (request, bytes, requestSignal) =>");
const end = source.indexOf("        onProgress: (stage", start);
assert(start >= 0 && end > start);
const javascript = new Bun.Transpiler({ loader: "ts" }).transformSync(`const route = { ${source.slice(start, end)} }; return route.hostIo;`);
const create = new Function("options", "routeWgpuHubDiscoveryV1", "hubDiscovery", "pageHostIo", "hubSource", javascript);
const mount = new AbortController();
let activeSignal: AbortSignal | undefined;
const hostIo = create({ signal: mount.signal }, async () => null, undefined, (_request: string, _bytes: unknown, signal: AbortSignal) => {
  activeSignal = signal;
  return "fixture";
}, null);
const worker = new AbortController();
await hostIo(JSON.stringify({ op: "extension-store-groups" }), null, worker.signal);
assert.equal(activeSignal, worker.signal);
worker.abort();
assert.equal(activeSignal.aborted, true);
assert.equal(mount.signal.aborted, false);
await hostIo(JSON.stringify({ op: "extension-store-groups" }), null);
assert.equal(activeSignal, mount.signal);
console.log("Browser frame host IO forwards the cancelled worker request and the mount fallback to the page transport.");
