import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { durableOwner, durableStorage } from "./offline-durable-owner.mjs";
import { createOfflineRuntime } from "./offline-worker-draft.mjs";

const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixture = await read("offline-durable-cases.json"), schema = await read("offline-durable-cases.schema.json");
const valid = new (createRequire(import.meta.url)("ajv"))().compile(schema);
const sha = data => createHash("sha256").update(data).digest("hex");
const manifests = Object.fromEntries(Object.entries(fixture.releases).map(([generation, files]) => [generation, { generation, assets: Object.entries(files).map(([url, data]) => ({ url, length: Buffer.byteLength(data), sha256: sha(data) })) }]));

async function evaluate(scenario) {
  const storage = durableStorage(), leases = new Map();
  let crash = "";
  const fresh = () => durableOwner(storage, { authorizeManifest: async manifest => Object.values(manifests).some(known => JSON.stringify(known) === JSON.stringify(manifest)), fault: phase => { if (phase === crash) throw new Error("simulated power loss"); } });
  let owner = fresh();
  const actual = [];
  for (const { op, args, expect } of scenario.steps) {
    let value;
    if (op === "begin") { leases.set(args[0], await owner.begin(manifests[args[0]])); value = true; }
    else if (op === "stage") { const [gen, path] = args, asset = manifests[gen].assets.find(row => row.url === path); await owner.stage(leases.get(gen), asset, new Response(fixture.releases[gen][path]).body); value = true; }
    else if (op === "commit" || op === "crash") {
      crash = op === "crash" ? args[1] : "";
      try { await owner.commit(leases.get(args[0])); value = true; } catch { value = false; }
      crash = "";
    } else if (op === "restart") { owner = fresh(); value = await owner.recover(); leases.clear(); }
    else if (op === "cancel") value = await owner.cancel(leases.get(args[0]));
    else if (op === "pin") value = await owner.pinNavigation({ resultingClientId: args[0], clientId: args[1], update: args[2], safe: args[3] });
    else if (op === "read") { const gen = await owner.pinForClient(args[0]), result = gen ? await owner.readVerified(gen, args[1]) : null; value = result ? await result.text() : null; }
    else if (op === "lose") { const release = owner.state().releases.get(args[0]); value = storage.caches.get(release.cache).delete(args[1]); }
    else if (op === "close") value = await owner.close(args[0]);
    else if (op === "evict") value = await owner.evict(args[0]);
    else throw new Error("unknown operation " + op);
    assert.deepEqual(value, expect, scenario.name + " " + op + " " + JSON.stringify(args));
    actual.push(value);
  }
  return actual;
}

test("durable model matches neutral vectors and independent SQLite transaction oracle", async () => {
  assert.ok(valid(fixture), JSON.stringify(valid.errors));
  const actual = [];
  for (const scenario of fixture.cases) actual.push(await evaluate(scenario));
  const path = fileURLToPath(new URL("offline-durable-oracle.py", import.meta.url));
  const run = spawnSync("repo", ["tools", "exec", "--light", "python", "--", path], { input: JSON.stringify(fixture), encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const line = run.stdout.split("\n").find(value => value.startsWith("[["));
  assert.ok(line, run.stdout);
  assert.deepEqual(JSON.parse(line), actual);
});

test("integrity, authorization, cancellation and deadline prevent publication", async () => {
  const storage = durableStorage(), owner = durableOwner(storage, { authorizeManifest: async m => m.generation === "one" });
  await assert.rejects(owner.begin(manifests.two), /unverified/);
  const token = await owner.begin(manifests.one), asset = manifests.one.assets[0];
  await assert.rejects(owner.stage(token, asset, new Response("wrong").body), /integrity/);
  const abort = new AbortController(); abort.abort();
  await assert.rejects(owner.stage(token, asset, new Response(fixture.releases.one[asset.url]).body, { signal: abort.signal }), /cancelled/);
  await assert.rejects(owner.commit(token, { deadline: 1, clock: { now: () => 1 } }), /deadline/);
  assert.equal(owner.state().current, null);
  assert.equal(await owner.cancel(token), true);
  await assert.rejects(owner.stage(token, asset, new Response(fixture.releases.one[asset.url]).body), /foreign asset/);
});


test("existing worker contract preserves old pin and fails closed on missing cached member", async () => {
  const storage = durableStorage(), origin = "https://pdf.inventory.invalid", path = "/renderer-modules/core.js";
  const make = label => {
    const content = { version: 1, assets: [["/", "html " + label], ["/index.html", "html " + label], [path, "core " + label]].map(([url, bytes]) => ({ url, length: Buffer.byteLength(bytes), sha256: sha(bytes) })) };
    return { ...content, generation: sha(JSON.stringify(content)) };
  };
  const one = make("one"), two = make("two"); let source = new Map(), network = 0;
  const owner = durableOwner(storage, { authorizeManifest: async manifest => [one.generation, two.generation].includes(manifest.generation) });
  const runtime = createOfflineRuntime({ origin, owner, fetchStatic: async request => { network++; return new Response(source.get(new URL(request.url).pathname)); }, verifyManifest: async manifest => { const { generation, ...content } = manifest; return sha(JSON.stringify(content)) === generation; }, clock: { now: () => 0 } });
  const select = label => { source = new Map([["/", "html " + label], ["/index.html", "html " + label], [path, "core " + label]]); };
  const req = (url, mode = "cors") => ({ url: origin + url, method: "GET", mode });
  select("one"); await runtime.install(one, { deadline: 100 });
  assert.equal(await (await runtime.route(req("/", "navigate"), { resultingClientId: "old" })).text(), "html one");
  select("two"); await runtime.install(two, { deadline: 100 });
  assert.equal(await (await runtime.route(req(path), { clientId: "old" })).text(), "core one");
  assert.equal(await (await runtime.route(req("/", "navigate"), { clientId: "old", resultingClientId: "new", update: true, safe: true })).text(), "html two");
  assert.equal(await (await runtime.route(req(path), { clientId: "new" })).text(), "core two");
  const before = network, release = owner.state().releases.get(one.generation);
  storage.caches.get(release.cache).delete("/index.html");
  assert.equal((await runtime.route(req(path), { clientId: "old" })).status, 503);
  assert.equal(await (await runtime.route(req(path), { clientId: "new" })).text(), "core two");
  assert.equal(network, before);
});


test("exclusive recovery removes unreferenced cache after interrupted cleanup", async () => {
  const storage = durableStorage(), owner = durableOwner(storage, { authorizeManifest: async () => true });
  const token = await owner.begin(manifests.one);
  storage.caches.set("candidate-900", new Map());
  storage.caches.set("unrelated", new Map());
  assert.equal(await owner.recover(), 1);
  assert.equal(storage.caches.has(token), false);
  assert.equal(storage.caches.has("candidate-900"), false);
  assert.equal(storage.caches.has("unrelated"), true);
});

test("admission holds a snapshot across asynchronous authorization", async () => {
  const storage = durableStorage(); let resume;
  const gate = new Promise(resolve => { resume = resolve; });
  const owner = durableOwner(storage, { authorizeManifest: async verified => { await gate; return verified.generation === "one" && verified.assets[0].url === manifests.one.assets[0].url; } });
  const input = structuredClone(manifests.one), pending = owner.begin(input);
  input.generation = "other"; input.assets[0].url = "/changed"; resume();
  const token = await pending, held = owner.state().candidates.get(token).manifest;
  assert.equal(held.generation, "one"); assert.equal(held.assets[0].url, manifests.one.assets[0].url);
});
