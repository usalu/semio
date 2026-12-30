/** 🧺️ Reclaims the completed descriptor compiler lane while its authenticated output remains leased. */
import assert from "node:assert/strict";
import { readFile, statfs } from "node:fs/promises";
import { join } from "node:path";
import { readLaneV1, removeLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";

const cache = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const source = "/Users/ueli/.l/3f08/c/89c8c7948982";
const agent = "01a2b28b-1b88-7cb1-91d7-ddda9a9175ad";
const descriptor = "qd30b79";
const guest = "p1c3d1f";
const native = "20261228T063326400Z-9286-2uy1ek";
const guard = "20261228T063633455Z-18696-daj98h";
const verification = "20261228T073055569Z-2387-1t6ifs";
const reply = "293157ce63b9434c974ae791d5c90649";
const replyDirectory = join(".cache/b/p/m/eh", reply);
const records = ".cache/f/runs";
const json = async path => JSON.parse(await readFile(path, "utf8"));
const record = id => json(join(records, id, "run.json"));
const log = id => readFile(join(records, id, "output.log"), "utf8");
const row = async (id, field) => JSON.parse((await log(id)).split("\n").find(line => line.startsWith(`{"${field}":`)) ?? "null");
const freeBytes = async () => {
  const { bsize, bavail } = await statfs(cache);
  return bsize * bavail;
};

const before = await freeBytes();
if (before >= 6400 * 1048576) {
  console.log(JSON.stringify({ retained: descriptor, freeBytes: before }));
  process.exit(0);
}
assert.equal((await record(native)).state, "running");
assert.match(await log(native), new RegExp(`CARGO_BUILD_BUILD_DIR=${cache}/l/${guest}\\n`, "u"));
assert.equal((await record(guard)).state, "running");
assert.equal((await record(verification)).exitCode, 0);
const held = await row(guard, "heldPredecessor");
const verified = await row(verification, "predecessor");
assert.deepEqual([held.heldPredecessor, held.source, held.nativeRun, verified.predecessor, verified.source], [reply, source, native, reply, source]);
assert.equal(held.sha256, verified.sha256);
assert.equal((await json(join(replyDirectory, "handoff.json"))).evidence.binarySha256, verified.sha256);

const old = readLaneV1(cache, descriptor);
const keep = readLaneV1(cache, guest);
assert.ok(old && keep);
assert.equal(old.agent, agent);
assert.equal(keep.agent, agent);
assert.equal(old.session, keep.session);
assert.deepEqual(old.crates, ["semio-plugin-describe"]);
assert.deepEqual(keep.crates, ["semio-hub-layout-component"]);
for (const lane of [descriptor, guest]) {
  assert.equal((await json(join(cache, "l", lane, "semio-snapshot-root.json"))).root, source);
}
assert.ok(removeLaneV1(cache, descriptor, "lane", Date.now(), () => readLaneV1(cache, guest)?.origin === keep.origin), "The completed descriptor compiler lane must have no live holders");
assert.equal(readLaneV1(cache, descriptor), undefined);
assert.equal(readLaneV1(cache, guest)?.origin, keep.origin);
assert.equal((await json(join(replyDirectory, "handoff.json"))).evidence.binarySha256, verified.sha256);
console.log(JSON.stringify({ keptGuest: guest, keptDescriptor: reply, reclaimed: descriptor, freeBytesBefore: before, freeBytesAfter: await freeBytes() }));
