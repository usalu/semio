import assert from "node:assert/strict";
import { existsSync, readFileSync, realpathSync, statfsSync, statSync } from "node:fs";
import { removeIdleLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";

const cache = "/Users/ueli/.l/o/3f08/x/p-d3308c31/m/u";
const lane = cache + "/l/p503883";
if (!existsSync(lane)) {
  console.log("The compiler owner already retired the prior Raster lane.");
  process.exit(0);
}

assert.equal(realpathSync(cache), cache);
assert.equal(statSync(lane).dev, statSync(cache).dev);
const receipt = JSON.parse(readFileSync(lane + "/lane.json", "utf8"));
assert.equal(receipt.workspace, "3f08bbea4d32");
assert.equal(receipt.agent, "01a29133-b6f5-77c1-b05e-1e508f32987e");
assert.equal(receipt.origin, "d2ee0c5b95f95e783a71f2b67935536a6c74ec11e043a26958df5a91f4301eee");
assert.deepEqual(receipt.crates, ["semio-hub-raster-component"]);
assert.equal(receipt.holdUntilMs, 1797822121089);
assert(Date.now() > receipt.holdUntilMs);
assert.equal(JSON.parse(readFileSync(lane + "/semio-snapshot-root.json", "utf8")).root, "/Users/ueli/.l/o/3f08/c/5d8eb54827f6");

function freeMiB(): number {
  const capacity = statfsSync(cache, { bigint: true });
  return Number(capacity.bavail * capacity.bsize / 1048576n);
}

const before = freeMiB();
if (before >= 6100) {
  console.log(JSON.stringify({ retained: "p503883", freeMiB: before }));
  process.exit(0);
}

const reclaimed = removeIdleLaneV1(cache, "p503883", Date.now(), (event, detail) => console.log(event, JSON.stringify(detail)), error => console.error(String(error)));
console.log(JSON.stringify({ reclaimed, freeMiBBefore: before, freeMiBAfter: freeMiB() }));
if (!reclaimed && existsSync(lane)) process.exitCode = 2;
