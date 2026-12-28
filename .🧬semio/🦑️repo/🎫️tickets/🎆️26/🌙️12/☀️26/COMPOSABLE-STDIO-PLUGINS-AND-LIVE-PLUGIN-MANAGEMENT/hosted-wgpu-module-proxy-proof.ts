import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020";
import { createScopedTrustedModuleProxyV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy";
const schema = JSON.parse(await readFile(root + "/🧬️schema/🔣️.json", "utf8"));
const routes = JSON.parse(await readFile(root + "/🧪️tests/🔣️routes.json", "utf8"));
const fixtures = JSON.parse(await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧪️tests/🧫️fixtures/🧩️plugin-module/🔣️.json", "utf8"));
const ajv = new Ajv2020({ strict: false });
ajv.addSchema(schema);
const verifyScope = ajv.compile({ $ref: schema.$id + "#/$defs/Scope" });
const manifest = new TextEncoder().encode(fixtures.canonical.bytesUtf8);
const bundle = JSON.parse(fixtures.canonical.bytesUtf8);
const hash = fixtures.canonical.sha256;
const file = bundle.files.find(file => file.path === bundle.entry);
const filePath = "/" + hash + "/" + file.path.split("/").map(encodeURIComponent).join("/");
const fileBytes = Uint8Array.from(Buffer.from(fixtures.contents[file.path], "hex"));
const record = { ...fixtures.record, bundleSha256: hash, bundleByteLength: manifest.byteLength, entry: bundle.entry, dependencies: [], dialectArtifactKinds: [], extendsPluginId: null };
const outside = { ...record, pluginId: "outside", packageId: "semio:outside", bundleSha256: "b".repeat(64) };
let index = { schema: "semio.os.plugin-module-index/v1", generationId: "a".repeat(64), modules: [record, outside] };
const route = schema.$defs.Policy.const.mount;
const uiOrigin = "http://127.0.0.1:32017";
let scope = { revision: "c".repeat(64), pluginIds: ["note"] };
assert(verifyScope(scope));
assert(!verifyScope({ ...scope, pluginIds: ["note", "note"] }));
const calls: string[] = [];
let badFileLength = false;
let badManifest = false;
let onFile: (() => void) | undefined;
let beforeIndex: (() => Promise<void>) | undefined;
const upstream = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const path = new URL(request.url).pathname;
  assert.equal(request.headers.get("authorization"), null);
  assert.equal(request.headers.get("cookie"), null);
  calls.push(path);
  if (path === "/trusted-catalog/plugin-modules") {
    const selected = index;
    await beforeIndex?.();
    return Response.json(selected);
  }
  if (path.endsWith(filePath)) {
    onFile?.();
    const bytes = badFileLength ? new Uint8Array([...fileBytes, 0]) : fileBytes;
    return new Response(bytes, { headers: { "set-cookie": "must-not-forward=1" } });
  }
  if (path.endsWith("/" + hash)) {
    const bytes = manifest.slice();
    if (badManifest) bytes[0] = 0;
    return new Response(bytes);
  }
  return new Response(null, { status: 404 });
} });
try {
  const options = { hubOrigin: "http://127.0.0.1:" + upstream.port + "/", uiOrigin, readScope: async () => scope };
  for (const hubOrigin of ["http://outside.test", "https://example.test/elsewhere", "http://127.0.0.1/?", "http://user@127.0.0.1"]) {
    assert.throws(() => createScopedTrustedModuleProxyV1({ ...options, hubOrigin }));
  }
  const adapt = createScopedTrustedModuleProxyV1(options);
  const get = (suffix = "", requestInit?: RequestInit) => adapt(new Request(uiOrigin + route + suffix, requestInit));
  for (const row of routes) {
    const response = await adapt(new Request(uiOrigin + (row.path ?? route + row.suffix.replace("$bundle", hash)), { method: row.method, headers: row.crossSite ? { "sec-fetch-site": "cross-site" } : {} }));
    assert.equal(response?.status ?? null, row.status, row.name);
  }
  assert.deepEqual((await (await get())!.json()).modules, [record]);
  const beforeDenied = calls.length;
  assert.equal((await get("/" + outside.bundleSha256))!.status, 404);
  assert.equal((await get(filePath))!.status, 404);
  assert.equal(calls.length, beforeDenied);
  badManifest = true;
  assert.equal((await get("/" + hash))!.status, 503);
  assert.equal((await get(filePath))!.status, 404);
  badManifest = false;
  assert.deepEqual(new Uint8Array(await (await get("/" + hash))!.arrayBuffer()), manifest);
  assert.equal((await get("/" + hash + "/missing.js"))!.status, 404);
  const fetched = (await get(filePath, { headers: { cookie: "caller=1", authorization: "Bearer caller" } }))!;
  assert.deepEqual(new Uint8Array(await fetched.arrayBuffer()), fileBytes);
  assert.equal(fetched.headers.get("set-cookie"), null);
  assert.equal(fetched.headers.get("x-content-type-options"), "nosniff");
  badFileLength = true;
  assert.equal((await get(filePath))!.status, 503);
  badFileLength = false;
  const aborting = new AbortController();
  onFile = () => aborting.abort();
  assert.equal((await get(filePath, { signal: aborting.signal }))!.status, 503);
  onFile = undefined;

  let observedOldRead!: () => void;
  let finishOldRead!: () => void;
  const oldReadEntered = new Promise<void>(resolve => { observedOldRead = resolve; });
  const heldOldRead = new Promise<void>(resolve => { finishOldRead = resolve; });
  beforeIndex = async () => { observedOldRead(); await heldOldRead; };
  const oldResponse = get();
  await oldReadEntered;
  beforeIndex = undefined;
  index = { ...index, generationId: "e".repeat(64) };
  assert.equal((await (await get())!.json()).generationId, index.generationId);
  finishOldRead();
  assert.equal((await oldResponse)!.status, 503);
  assert.equal((await get(filePath))!.status, 404);
  assert.equal((await get("/" + hash))!.status, 200);

  onFile = () => { scope = { revision: "d".repeat(64), pluginIds: ["outside"] }; };
  assert.equal((await get(filePath))!.status, 404);
  assert.deepEqual((await (await get())!.json()).modules, [outside]);
  assert.equal((await get("/" + hash))!.status, 404);
  scope = { revision: "f".repeat(64), pluginIds: ["note"] };
  index = { ...index, modules: [{ ...record, dependencies: [{ pluginId: "outside", version: "=0.1.0" }] }, outside] };
  assert.deepEqual((await (await get())!.json()).modules, []);
  assert.equal((await get("/" + hash))!.status, 404);
} finally {
  await upstream.stop(true);
}
console.log("PASS actual scoped proxy, canonical module fixture, Ajv scope, exact bytes and changed issuance");
