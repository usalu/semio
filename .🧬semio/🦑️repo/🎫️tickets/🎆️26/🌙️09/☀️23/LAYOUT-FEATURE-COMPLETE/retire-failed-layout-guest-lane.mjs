/** 🧹️ Reclaims the failed and idle Layout proof lane while preserving the live reduced build. */
import assert from "node:assert/strict";
import { mkdir, readFile, statfs, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { readLaneV1, releaseGuardedLaneRestartHoldV1, removeLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const cache = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const prior = "p1c3d1f";
const current = "p3a5c4a";
const oldSource = "/Users/ueli/.l/3f08/c/89c8c7948982";
const currentSource = "/Users/ueli/.l/3f08/c/4cacfb593505";
const agent = "01a2b28b-1b88-7cb1-91d7-ddda9a9175ad";
const priorRun = "20261228T090910602Z-45057-vdbiw1";
const priorInstall = "20261228T090910652Z-45068-ehqno6";
const nativeRun = "20261228T092443385Z-84227-6yk66q";
const json = async path => JSON.parse(await readFile(path, "utf8"));
const attribute = (id, file) => join(".cache/f/runs", id, file);
const record = id => json(attribute(id, "run.json"));
const log = id => readFile(attribute(id, "output.log"), "utf8");
const free = async () => {
  const { bsize, bavail } = await statfs(cache);
  return bsize * bavail;
};
const before = await free();
if (before >= 6400 * 1048576) {
  console.log(JSON.stringify({retained: prior, freeBytes: before}));
  process.exit(0);
}
assert.equal((await record(priorRun)).state, "failed");
assert.equal((await record(priorInstall)).state, "failed");
const priorOutput = await log(priorRun);
assert.ok(priorOutput.includes(oldSource));
assert.match(priorOutput, /1848 MB, above its library ceiling of 1536 MB/u);

assert.equal((await record(nativeRun)).state, "running");
const currentOutput = await log(nativeRun);
assert.ok(currentOutput.includes(currentSource));
assert.ok(currentOutput.includes(`CARGO_BUILD_BUILD_DIR=${cache}/l/${current}`));
assert.match(currentOutput, /"kind":"descriptor-emitter-prerequisite".+"stage":"complete","result":"fresh"/u);

const old = readLaneV1(cache, prior);
const keep = readLaneV1(cache, current);
assert.ok(old && keep);
assert.equal(old.agent, agent);
assert.equal(keep.agent, agent);
assert.equal(old.session, keep.session);
assert.notEqual(old.origin, keep.origin);
assert.deepEqual(old.crates, ["semio-hub-layout-component"]);
assert.deepEqual(keep.crates, old.crates);
const root = id => json(join(cache, "l", id, "semio-snapshot-root.json")).then(row => row.root);
assert.equal(await root(prior), oldSource);
assert.equal(await root(current), currentSource);

const archive = fileURLToPath(new URL("./🗑️generated/layout-previous-guest", import.meta.url));
await mkdir(archive, {recursive:true});
await writeFile(join(archive, "terminal.txt"), priorOutput.split("\n").filter(line =>
  /library ceiling|report \/|snapshot\] source root/.test(line)).slice(-8).join("\n")+"\n");
await writeFile(join(archive, "lane.json"), JSON.stringify(old)+"\n");

const retained = () => readLaneV1(cache, current)?.origin === keep.origin;
assert.ok(retained());
const now = Date.now();
if (old.holdUntilMs > now) {
  assert.ok(releaseGuardedLaneRestartHoldV1(cache, prior, { ...old, snapshotRoot:oldSource }, now), "The original idle restart hold must match");
}
assert.ok(removeLaneV1(cache, prior, "lane", Date.now(), retained), "Reclamation must find the old writer idle");
assert.equal(readLaneV1(cache, prior), undefined);
assert.ok(retained());
console.log(JSON.stringify({ retained: current, reclaimed: prior, freeBytesBefore: before, freeBytesAfter: await free() }));
