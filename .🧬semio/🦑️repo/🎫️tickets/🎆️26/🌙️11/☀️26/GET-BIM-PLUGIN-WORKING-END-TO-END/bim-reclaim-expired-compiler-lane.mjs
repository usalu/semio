import assert from "node:assert/strict";
import { readFileSync, statfsSync, statSync } from "node:fs";
import { join } from "node:path";
import { removeIdleLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";

const image = "/Users/ueli/.l/3f08/x/p-16c1dec9";
const mount = join(image, "m");
const root = join(mount, "u");
const id = "p92e181";
const lane = join(root, "l", id);
const before = statfsSync(mount, { bigint: true });
assert.notEqual(statSync(mount).dev, statSync(image).dev);
assert.equal(statSync(lane).dev, statSync(mount).dev);
assert.ok(before.bavail * before.bsize < 5280013037n, "The observed compiler headroom no longer needs reclamation");
const meta = JSON.parse(readFileSync(join(lane, "lane.json"), "utf8"));
assert.equal(meta.id, id);
assert.equal(meta.session, "a3fba9d52db0.a23vyxfzmgf");
assert.equal(meta.agent, "01a29125-0918-75d0-a2ca-be74be3d35ce");
assert.equal(meta.origin, "43380644521cabdea64a4f13d12cdc57bf4859be6e8deb5a5b073e7f08e175da");
assert.equal(meta.holdUntilMs, 1797814387727);
assert.equal(JSON.parse(readFileSync(join(lane, "semio-snapshot-root.json"), "utf8")).root, "/Users/ueli/.l/3f08/c/dbbba4dc02b5");
const now = Date.now();
assert.ok(now >= meta.holdUntilMs, "The exact old restart hold has not expired");
const removed = removeIdleLaneV1(root, id, now, (kind, facts) => console.log({ kind, facts }), error => console.error(error));
const after = statfsSync(mount, { bigint: true });
console.log({
  removed,
  beforeBytes: String(before.bavail * before.bsize),
  afterBytes: String(after.bavail * after.bsize),
});
if (!removed) process.exitCode = 3;
