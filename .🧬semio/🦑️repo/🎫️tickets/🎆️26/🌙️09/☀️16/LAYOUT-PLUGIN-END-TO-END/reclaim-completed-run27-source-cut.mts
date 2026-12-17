import assert from "node:assert/strict";
import { existsSync, lstatSync, readFileSync, readdirSync, realpathSync, statfsSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = realpathSync(process.cwd());
const host = "/System/Volumes/Data";
const retiredId = "f8701d8b3334";
const activeId = "ef5f70aba042";
const descriptorId = "6249dc346bd3";
const retiredDigest = "f8701d8b33346e2b4e5148156a2dbea4bf2e2fc015691f7576c30edbf5305bd2";
const owner = await import(pathToFileURL(join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const base = owner.checkoutSnapshotBaseV1(workspace);
const retired = join(base, retiredId);
const active = join(base, activeId);
const descriptor = join(base, descriptorId);
const hostDevice = lstatSync(host).dev;
const available = () => {
  const { bavail, bsize } = statfsSync(host);
  return bavail * bsize;
};

assert.equal(realpathSync(retired), retired);
assert.equal(lstatSync(retired).dev, hostDevice);
assert.equal(lstatSync(workspace).dev, hostDevice);
const receipt = JSON.parse(readFileSync(join(retired, ".snapshot.json"), "utf8"));
assert.equal(receipt.origin, workspace);
assert.equal(receipt.digest, retiredDigest);
assert.equal(receipt.files, 186145);
assert.equal(receipt.bytes, 1876534316);
assert.deepEqual(readdirSync(join(base, ".holders", retiredId)), []);
assert(lstatSync(active).isDirectory() && lstatSync(descriptor).isDirectory());
assert(readdirSync(join(base, ".holders", activeId)).length > 0);
const report = join(process.env.SEMIO_RUST_PARTITION_DIRECTORY!, "m/components/runs/wvKv3wT/r/report.md");
assert(lstatSync(report).isFile());

const availableBefore = available();
assert(availableBefore < 18 * 1024 ** 3);
const removed = await owner.retireCheckoutSnapshotV1({ workspace, id: retiredId });
const availableAfter = available();
assert(removed && !existsSync(retired));
assert(existsSync(active) && existsSync(descriptor) && existsSync(report));
console.log(JSON.stringify({ retiredId, retiredDigest, activeId, descriptorId, hostDevice, removed, availableBefore, availableAfter }));
