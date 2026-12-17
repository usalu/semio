/** 🧹️ Retires the exact idle procedural compiler lane through its repository custody owner. */
import assert from "node:assert/strict";
import { realpathSync, statfsSync } from "node:fs";
import { resolve } from "node:path";
import { readPoolV1, removeIdleLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";

const root = realpathSync(resolve(".cache/b/r/m/u"));
const id = "pdca38";
const mode = process.argv[2];
assert.ok(mode === "survey" || mode === "retire");
const lane = readPoolV1(root, Date.now()).find(row => row.id === id);
assert.ok(lane);
assert.equal(lane.workspace, "3f08bbea4d32");
assert.equal(lane.flavour, "prototype");
const freeBytes = () => {
  const mount = statfsSync(root);
  return mount.bsize * mount.bavail;
};
console.log(JSON.stringify({ mode, lane, freeBytes: freeBytes() }));
if (mode === "retire") {
  assert.ok(!lane.claimed && !lane.held && !lane.product && !lane.retained);
  const removed = removeIdleLaneV1(root, id, Date.now(), (event, details) => console.log(event, details), error => console.error(String(error)));
  console.log(JSON.stringify({ removed, freeBytes: freeBytes() }));
  if (!removed) process.exitCode = 1;
}
