/** ♻️ Returns obsolete Layout cache space after preserving its compiler observation. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, statfs } from "node:fs/promises";
import { join } from "node:path";
import { readLaneV1, releaseGuardedLaneRestartHoldV1, removeLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const cache = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const prior = "ped62de";
const current = "p1c3d1f";
const agent = "01a2b28b-1b88-7cb1-91d7-ddda9a9175ad";
const records = ".cache/f/runs";
const native = join(records, "20261228T060316187Z-85855-mcao0u");
const priorGuard = join(records, "20261228T060322291Z-86074-io0sl1");
const json = async path => JSON.parse(await readFile(path, "utf8"));
const freeBytes = async () => {
  const { bsize, bavail } = await statfs(cache);
  return bsize * bavail;
};
const sha = bytes => createHash("sha256").update(bytes).digest("hex");

assert.equal((await json(join(native, "run.json"))).state, "failed");
assert.match(await readFile(join(native, "output.log"), "utf8"), /NativeBuildStorageShortfallV1/u);
assert.notEqual((await json(join(priorGuard, "run.json"))).state, "running");
const before = await freeBytes();
assert.ok(before < 6_389_898_037, "The active proof needs compiler volume space");
const old = readLaneV1(cache, prior);
const keep = readLaneV1(cache, current);
assert.ok(old && keep);
assert.equal(old.agent, agent);
assert.equal(keep.agent, agent);
assert.equal(old.session, keep.session);
assert.notEqual(old.origin, keep.origin);
assert.deepEqual(old.crates, ["semio-hub-layout-component"]);
assert.deepEqual(keep.crates, old.crates);
const snapshot = id => json(join(cache, "l", id, "semio-snapshot-root.json")).then(row => row.root);
const snapshotRoot = await snapshot(prior);
assert.equal(snapshotRoot, "/Users/ueli/.l/3f08/c/a048734100d0");
assert.equal(await snapshot(current), "/Users/ueli/.l/3f08/c/89c8c7948982");
const archived = await readFile(new URL("./🗑️generated/layout-prior-offload-evidence/observation.json", import.meta.url));
assert.equal(sha(archived), "ca64311c621c879c1609afc75a1e8791b62d018440259d079d3bdd4745d80a91");

if (old.holdUntilMs > Date.now()) {
  assert.ok(releaseGuardedLaneRestartHoldV1(cache, prior, { ...old, snapshotRoot }, Date.now()), "The original idle restart hold must match");
}
assert.ok(removeLaneV1(cache, prior, "lane", Date.now(), () => readLaneV1(cache, current)?.origin === keep.origin), "Reclamation must find the old lane idle and keep the current cut");
assert.equal(readLaneV1(cache, prior), undefined);
assert.equal(readLaneV1(cache, current)?.origin, keep.origin);
console.log(JSON.stringify({ retained: current, reclaimed: prior, freeBytesBefore: before, freeBytesAfter: await freeBytes() }));
