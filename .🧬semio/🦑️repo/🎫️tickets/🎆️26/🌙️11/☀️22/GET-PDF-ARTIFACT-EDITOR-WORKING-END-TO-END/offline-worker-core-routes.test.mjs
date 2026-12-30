import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { createOfflineRuntime } from "./offline-worker-draft.mjs";

const origin = "https://pdf.inventory.invalid";
const json = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixture = await json("offline-worker-core-routes.json");
const schema = await json("offline-worker-core-routes.schema.json");
const validate = new (createRequire(import.meta.url)("ajv"))().compile(schema);
const hash = input => createHash("sha256").update(input).digest("hex");
const descriptor = "/%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%93%98%EF%B8%8Fstdio-pdf/%F0%9F%94%A3%EF%B8%8F.json";

function makeRelease(contents) {
  const componentSha256 = fixture.componentTags[contents].repeat(2);
  const bytes = new Map([["/", "index"], ["/index.html", "index"], [descriptor, contents], [fixture.core, contents]]);
  const assets = [...bytes].map(([url, data]) => ({ url, length: Buffer.byteLength(data), sha256: hash(data) }))
    .sort((a, b) => a.url < b.url ? -1 : a.url > b.url ? 1 : 0);
  const payload = {
    schema: "semio.pdf.offline-release-inventory/v1", siteSha256: hash("site " + contents),
    captureSha256: hash("capture " + contents), componentSha256, assets,
    coreRoutes: [{ asset: fixture.core, request: fixture.core + "?h=" + componentSha256.slice(0, 32) }],
  };
  return { bytes, manifest: { ...payload, generation: hash(JSON.stringify(payload)) } };
}

function fixtureOwner() {
  let payload = new Map(), current;
  const releases = new Map(), pins = new Map(), candidates = new Map();
  const owner = {
    async begin(manifest) {
      const token = manifest.generation;
      candidates.set(token, { manifest, bytes: new Map() });
      return token;
    },
    async stage(token, asset, body) {
      const data = await new Response(body).text();
      candidates.get(token).bytes.set(asset.url, data);
      return { length: Buffer.byteLength(data), sha256: hash(data) };
    },
    async commit(token) {
      releases.set(token, candidates.get(token));
      candidates.delete(token);
      current = token;
    },
    async cancel(token) { candidates.delete(token); },
    async pinNavigation({ resultingClientId }) {
      pins.set(resultingClientId, current);
      return current;
    },
    async pinForClient(client) { return pins.get(client); },
    async resolveCoreAsset(generation, exactUrl) {
      return releases.get(generation)?.manifest.coreRoutes.find(({ request }) => request === exactUrl)?.asset;
    },
    async readVerified(generation, path) {
      const release = releases.get(generation);
      const data = release?.bytes.get(path);
      const integrity = release?.manifest.assets.find(({ url }) => url === path)?.sha256;
      return data !== undefined && hash(data) === integrity ? new Response(data) : null;
    },
    async readVerifiedHead(generation, path) {
      const release = releases.get(generation);
      const asset = release?.manifest.assets.find(({ url }) => url === path);
      if (!asset || !release?.bytes.has(path)) return null;
      return new Response(null, { headers: {
        "Content-Type": "application/json", "Content-Length": String(asset.length), ETag: '"' + asset.sha256 + '"',
      } });
    },
    unavailable(reason) { return new Response(reason, { status: 503 }); },
  };
  const fetchStatic = async request => new Response(payload.get(new URL(request.url).pathname) ?? "not found");
  const verifyManifest = async ({ generation, ...manifest }) => hash(JSON.stringify(manifest)) === generation;
  const runtime = () => createOfflineRuntime({ origin, owner, fetchStatic, verifyManifest, clock: { now: () => 0 } });
  return { runtime, owner, setBytes: bytes => { payload = bytes; } };
}

test("known core aliases resolve only through the already pinned release", async () => {
  assert.ok(validate(fixture), JSON.stringify(validate.errors));
  const owner = fixtureOwner();
  let runtime = owner.runtime();
  for (const client of ["old", "fresh"]) {
    const { bytes, manifest } = makeRelease(client);
    owner.setBytes(bytes);
    await runtime.install(manifest, { deadline: 100 });
    const page = await runtime.route({ url: origin + "/", method: "GET", mode: "navigate" }, { resultingClientId: client });
    assert.equal(page.status, 200);
  }
  runtime = owner.runtime();
  const observations = [];
  for (const item of fixture.cases) {
    const query = item.query.replaceAll("$OLD", fixture.componentTags.old).replaceAll("$NEW", fixture.componentTags.fresh);
    const response = await runtime.route({ url: origin + fixture.core + query, method: "GET", mode: "cors" }, { clientId: item.client });
    assert.equal(response.status, item.expected ? 200 : 503);
    observations.push(response.status === 200 ? await response.text() : null);
  }
  assert.deepEqual(observations, fixture.cases.map(item => item.expected));
  const oracle = fileURLToPath(new URL("offline-worker-core-routes-oracle.py", import.meta.url));
  const checked = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? "python3", [oracle], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(checked.status, 0, checked.stderr);
  assert.deepEqual(JSON.parse(checked.stdout), observations);
});

test("descriptor HEAD comes from the pinned generation without a body or network fetch", async () => {
  const owner = fixtureOwner();
  const runtime = owner.runtime();
  for (const client of ["old", "fresh"]) {
    const { bytes, manifest } = makeRelease(client);
    owner.setBytes(bytes);
    await runtime.install(manifest, { deadline: 100 });
    await runtime.route({ url: origin + "/", method: "GET", mode: "navigate" }, { resultingClientId: client });
  }
  owner.setBytes(new Map());
  const cases = await json("offline-worker-head-cases.json");
  const observed = [];
  for (const item of cases) {
    const response = await runtime.route({ url: origin + descriptor + item.query, method: "HEAD", mode: "cors", cache: "no-store" }, { clientId: item.client });
    assert.equal(response.body, null);
    assert.equal(response.status, item.status);
    if (item.status === 200) assert.equal(response.headers.get("content-type"), "application/json");
    observed.push([response.status, response.headers.get("etag")]);
  }
  assert.notEqual(observed[0][1], observed[1][1]);
  const oracle = fileURLToPath(new URL("offline-worker-head-oracle.py", import.meta.url));
  const checked = spawnSync(process.env.PDF_ACCEPTANCE_PYTHON ?? "python3", [oracle], { input: JSON.stringify(cases), encoding: "utf8" });
  assert.equal(checked.status, 0, checked.stderr);
  assert.deepEqual(JSON.parse(checked.stdout), observed);
});

test("capture owner refuses inconsistent, duplicate and unauthenticated route records", async () => {
  const owner = fixtureOwner(), { bytes, manifest } = makeRelease("old"), runtime = owner.runtime();
  owner.setBytes(bytes);
  const first = manifest.coreRoutes[0];
  const install = plan => runtime.install(plan, { deadline: 100 });
  await assert.rejects(install({ ...manifest, coreRoutes: [first, first] }), /sealed core route/);
  await assert.rejects(install({ ...manifest, coreRoutes: [{ ...first, request: first.request + "&extra" }] }), /sealed core route/);
  await assert.rejects(install({ ...manifest, generation: "0".repeat(64) }), /generation mismatch/);
  delete owner.owner.resolveCoreAsset;
  await assert.rejects(install(manifest), /generation owner/);
});
