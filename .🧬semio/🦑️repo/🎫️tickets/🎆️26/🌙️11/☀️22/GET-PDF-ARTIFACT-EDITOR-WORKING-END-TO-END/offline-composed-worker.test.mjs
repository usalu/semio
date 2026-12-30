import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { IDBFactory, FakeCaches, FakeLocks } from "./offline-browser-owner-fakes.mjs";
import { createBrowserOfflineOwner } from "./offline-browser-owner.mjs";
import { createOfflineRuntime } from "./offline-worker-draft.mjs";
import { makeVersionEnvelope, validVersionEnvelope, versionPaths, withVersionRoutes } from "./offline-version-routes.mjs";
import { composeOriginFetch } from "./offline-composed-worker.mjs";

const origin = "https://pdf.inventory.invalid", encode = parts => "/" + parts.map(encodeURIComponent).join("/");
const dir = ["🔌️plugin-modules", "📘️stdio-pdf"], descriptor = encode([...dir, "🔣️.json"]), core = encode([...dir, "sample.core.wasm.gz.bin"]);
const hash = data => createHash("sha256").update(data).digest("hex"), hashJson = value => hash(JSON.stringify(value));
const json = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const schema = await json("offline-sealed-inventory.schema.json"), validate = new (createRequire(import.meta.url)("ajv"))().compile(schema);
function release() {
  const bytes = new Map([["/", "html"], ["/index.html", "html"], [descriptor, "descriptor"], [core, "core"]]);
  for (const path of versionPaths) bytes.set(path, "version:" + path);
  const assets = [...bytes].map(([url, data]) => ({ url, length: Buffer.byteLength(data), sha256: hash(data) })).sort((a,b) => a.url < b.url ? -1 : a.url > b.url ? 1 : 0);
  const componentSha256 = hash("component"), content = { schema: "semio.pdf.offline-release-inventory/v1", siteSha256: hash("site"), captureSha256: hash("capture"), componentSha256, assets, coreRoutes: [{ asset: core, request: core + "?h=" + componentSha256.slice(0,32) }] };
  return { bytes, manifest: { ...content, generation: hashJson(content) } };
}
function dispatch(handler, request, context = {}) {
  let response, synchronous = true, count = 0;
  const event = { request, ...context, respondWith(promise) { assert.equal(synchronous, true); count++; response = promise; } };
  const claimed = handler(event); synchronous = false;
  assert.equal(count, claimed ? 1 : 0);
  return { claimed, response };
}

test("sealed admission survives restart and composes pinned offline h/v/HEAD behind the broker", async () => {
  const { bytes, manifest } = release(); assert.ok(validate(manifest), JSON.stringify(validate.errors));
  const envelope = await makeVersionEnvelope(manifest, "101"), indexedDB = new IDBFactory(), caches = new FakeCaches(), locks = new FakeLocks();
  let network = 0, brokerCalls = 0, envelopeReads = 0;
  const config = { indexedDB, caches, locks, crypto: webcrypto, origin, databaseName: "composition", cachePrefix: "composition:", maxAssetBytes: 4096,
    authorizeManifest: async candidate => JSON.stringify(candidate) === JSON.stringify(manifest), authorizeRecovery: async proof => proof === "exclusive-recovery",
    versionForManifest: async () => { envelopeReads++; return envelope; }, authorizeVersionEnvelope: async (candidate, actual) => await validVersionEnvelope(actual, candidate.generation) && JSON.stringify(actual) === JSON.stringify(envelope),
    mimeTypeForPath: path => path.endsWith(".json") ? "application/json" : path.endsWith(".js") ? "text/javascript" : path.endsWith(".bin") ? "application/octet-stream" : "text/html" };
  let owner = await createBrowserOfflineOwner(config);
  const fetchStatic = async request => { network++; const value = bytes.get(new URL(request.url).pathname); return value === undefined ? new Response(null, { status: 404 }) : new Response(value); };
  const verifyManifest = async ({ generation, ...content }) => hashJson(content) === generation;
  let runtime = createOfflineRuntime({ origin, owner, fetchStatic, verifyManifest, clock: { now: () => 0 } });
  await runtime.install(manifest, { deadline: 100 }); assert.equal(envelopeReads, 1);
  const broker = { async serve() { brokerCalls++; return new Response("plugin broker"); } };
  const compose = () => composeOriginFetch({ origin, broker, staticRuntime: runtime, versionRuntime: withVersionRoutes({ origin, base: runtime, owner }), contextForEvent: event => ({ clientId: event.clientId, resultingClientId: event.resultingClientId }) });
  let handle = compose();
  const req = (path, method = "GET", mode = "cors") => ({ url: origin + path, method, mode });
  const nav = dispatch(handle, req("/", "GET", "navigate"), { resultingClientId: "tab" });
  assert.equal(await (await nav.response).text(), "html");
  const initialNetwork = network;
  await owner.closeDatabase();
  owner = await createBrowserOfflineOwner({ ...config, versionForManifest: async () => { throw new Error("must not reacquire token after restart"); } });
  assert.equal(await owner.recover("exclusive-recovery"), 0);
  runtime = createOfflineRuntime({ origin, owner, fetchStatic: async () => { throw new Error("offline network invoked"); }, verifyManifest, clock: { now: () => 0 } });
  handle = compose();
  const offlineNav = dispatch(handle, req("/", "GET", "navigate"), { clientId: "tab", resultingClientId: "tab-reloaded" });
  assert.equal(await (await offlineNav.response).text(), "html");
  const head = await dispatch(handle, req(descriptor, "HEAD"), { clientId: "tab-reloaded" }).response;
  assert.equal(head.status, 200); assert.equal(head.body, null); assert.equal(head.headers.get("content-type"), "application/json");
  const coreAnswer = await dispatch(handle, req(manifest.coreRoutes[0].request), { clientId: "tab-reloaded" }).response;
  assert.equal(await coreAnswer.text(), "core");
  assert.equal((await dispatch(handle, req(core + "?h=" + "0".repeat(32)), { clientId: "tab-reloaded" }).response).status, 503);
  for (const path of versionPaths) {
    const good = await dispatch(handle, req(path + "?v=101"), { clientId: "tab-reloaded" }).response;
    assert.equal(await good.text(), bytes.get(path));
    for (const query of ["?v=102", "?v=101&v=101", "?%76=101", ""]) assert.equal((await dispatch(handle, req(path + query), { clientId: "tab-reloaded" }).response).status, 503);
  }
  assert.equal((await dispatch(handle, req(versionPaths[0] + "?v=101"), { clientId: "unknown" }).response).status, 503);
  assert.equal(await (await dispatch(handle, req("/_semio/plugin-modules/example")).response).text(), "plugin broker");
  assert.equal(brokerCalls, 1); assert.equal(dispatch(handle, req("/documents/user.pdf")).claimed, false);
  assert.equal(dispatch(handle, { url: "https://another.invalid/path", method: "GET", mode: "cors" }).claimed, false);
  assert.equal(network, initialNetwork); await owner.closeDatabase();
});

test("broker precedence wins even if a future static claim overlaps", async () => {
  let staticCalls = 0, brokerCalls = 0;
  const handle = composeOriginFetch({ origin, broker: { async serve() { brokerCalls++; return new Response("broker"); } }, staticRuntime: { claims: () => true }, versionRuntime: { async route() { staticCalls++; return new Response("static"); } }, contextForEvent: () => ({}) });
  const result = dispatch(handle, { url: origin + "/_semio/plugin-modules/x?opaque=1", method: "GET", mode: "cors" });
  assert.equal(await (await result.response).text(), "broker"); assert.equal(brokerCalls, 1); assert.equal(staticCalls, 0);
});

test("a mismatched version envelope cannot be admitted with a release", async () => {
  const { manifest } = release(), envelope = await makeVersionEnvelope(manifest, "101");
  const owner = await createBrowserOfflineOwner({ indexedDB: new IDBFactory(), caches: new FakeCaches(), locks: new FakeLocks(), crypto: webcrypto, origin, databaseName: "bad-envelope", cachePrefix: "bad-envelope:", maxAssetBytes: 4096,
    authorizeManifest: async () => true, authorizeRecovery: async () => true, versionForManifest: async () => ({ ...envelope, inventoryGeneration: "0".repeat(64) }), authorizeVersionEnvelope: async () => true, mimeTypeForPath: () => "text/plain" });
  await assert.rejects(owner.begin(manifest), /version envelope/);
  assert.equal(await owner.pinNavigation({ resultingClientId: "tab" }), null); await owner.closeDatabase();
});


test("version envelope is snapshotted across asynchronous authorization", async () => {
  const { manifest, bytes } = release(), envelope = await makeVersionEnvelope(manifest, "101");
  let resume, entered;
  const gate = new Promise(resolve => { resume = resolve; }), started = new Promise(resolve => { entered = resolve; });
  const owner = await createBrowserOfflineOwner({ indexedDB: new IDBFactory(), caches: new FakeCaches(), locks: new FakeLocks(), crypto: webcrypto, origin, databaseName: "snapshot-envelope", cachePrefix: "snapshot-envelope:", maxAssetBytes: 4096,
    authorizeManifest: async () => true, authorizeRecovery: async () => true, versionForManifest: async () => envelope,
    authorizeVersionEnvelope: async (candidate, actual) => { entered(); await gate; return validVersionEnvelope(actual, candidate.generation); }, mimeTypeForPath: () => "text/plain" });
  const pending = owner.begin(manifest); await started;
  envelope.token = "999"; envelope.routes[0].request = "tampered"; resume();
  const token = await pending;
  for (const asset of manifest.assets) await owner.stage(token, asset, new Response(bytes.get(asset.url)).body);
  await owner.commit(token);
  const stored = await owner.readVersionEnvelope(manifest.generation);
  assert.equal(stored.token, "101"); assert.equal(await validVersionEnvelope(stored, manifest.generation), true);
  await owner.closeDatabase();
});
