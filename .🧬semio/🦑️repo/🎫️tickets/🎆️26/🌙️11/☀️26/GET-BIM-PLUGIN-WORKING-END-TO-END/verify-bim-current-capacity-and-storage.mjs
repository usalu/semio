import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync, statfsSync} from "node:fs";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const stage = join(import.meta.dir, "🗑️generated", "fleet-current-sampler-contract");
const hash = input => createHash("sha256").update(input).digest("hex");
const manifest = readFileSync(join(stage, "updates.json"));
assert.equal(hash(manifest), "56b1d8a0f339fbf04830e2aabf42373c090398d185a2a8b05167bd5c20096fe9");
const overlays = new Map(JSON.parse(manifest).map(([file, current, previous, next]) => {
    assert.equal(current, previous);
    const original = resolve(file);
    const pinned = readFileSync(join(stage, "tree", file));
    assert.equal(hash(readFileSync(original)), current, file);
    assert.equal(hash(pinned), next, file);
    return [original, {contents: pinned.toString(), loader: file.endsWith(".mjs") ? "js" : "ts"}];
}));
const stateDirectory = join(import.meta.dir, "🗑️generated", "state-opening-repair");
const stateManifest = readFileSync(join(stateDirectory, "manifest.json"));
assert.equal(hash(stateManifest), "32a5e5d12325f3832137e59a7f9ed2982aa2914a1f22a043c5793550d6f815b9");
const state = JSON.parse(stateManifest);
const stateSource = resolve(state.path);
const stateCandidate = readFileSync(join(stateDirectory, "opening.ts"));
assert.equal(hash(readFileSync(stateSource)), state.preimage);
assert.equal(hash(stateCandidate), state.postimage);
const observed = new Set();
const consumerModules = [...overlays.keys()];
overlays.set(stateSource, {contents: stateCandidate.toString(), loader: "ts"});
const escape = input => input.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
plugin({name: "exact-current-capacity-sampler", setup(builder) {
    builder.onLoad({filter: new RegExp("^(?:" + [...overlays.keys()].map(escape).join("|") + ")$")}, ({path}) => {
        observed.add(path);
        return overlays.get(path);
    });
}});
const entry = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts";
const {runCapacityCommandV1} = await import(pathToFileURL(resolve(entry)).href);
const lines = [];
const status = await runCapacityCommandV1(["status", "--json"], {environment: {...process.env, SEMIO_LANGUAGE: "en"}, write: line => lines.push(line)});
assert.equal(status, 0);
assert.equal(lines.length, 1);
const result = JSON.parse(lines[0]);
assert.ok(result.host && result.evaluation);
const consumers = consumerModules.filter(file => !file.includes("/🧪️tests/"));
const [collector, shard, runner, walk] = await Promise.all([
    consumers.find(file => file.includes("/🔌️host/")),
    consumers.find(file => file.includes("/🛰️shard/")),
    consumers.find(file => file.includes("/🌐️owner-pool/")),
    consumers.find(file => file.includes("/🏭️walk-farm/")),
].map(file => import(pathToFileURL(file).href)));
const hostMetrics = collector.hostMetricsSourcesV1({volumes: () => [], directory: process.cwd()}).memory();
assert.ok(hostMetrics.totalBytes > 0);
const self = shard.brokenSelfV1("g1-m15");
assert.ok(self.cores > 0);
assert.equal(shard.brokenJobsV1(undefined), 0);
const pool = await runner.defaultOwnerPoolCapacityV1({children: 32, childMegabytes: 1536});
assert.ok(pool.children >= 0);
const farm = walk.walkFarmCapacityV1();
assert.ok(farm.cpus > 0);
assert.ok(consumers.every(file => observed.has(file)));
const fs = statfsSync(process.cwd());
console.log(JSON.stringify({physicalFree: fs.bavail * fs.bsize, availableMegabytes: result.host.availableMegabytes, totalMegabytes: result.host.totalMegabytes, pressure: result.host.pressure, swapUsedMegabytes: result.host.swapUsedMegabytes, memoryFloorMegabytes: result.evaluation.floorMegabytes, headroomMegabytes: result.evaluation.headroomMegabytes, grants: result.grants.length, waiters: result.waiters.length, overlaysLoaded: [...observed].map(path => path.replace(process.cwd() + "/", ""))}));
