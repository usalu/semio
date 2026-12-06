import assert from "node:assert/strict";
import {existsSync, readFileSync, renameSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {attachHostCapacityProcessV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";

const environment = process.env;
const directory = environment.SEMIO_HOST_CAPACITY_DIRECTORY!;
const id = environment.SEMIO_HOST_CAPACITY_GRANT!;
const [first, second] = process.argv.slice(2).map(Number);
const record = join(directory, "grants", id + ".json");
const read = () => JSON.parse(readFileSync(record, "utf8"));
const wait = async (condition: () => boolean, budget = 22000) => {
 const deadline = Date.now() + budget;
 while (!condition()) {
  assert.ok(Date.now() < deadline, JSON.stringify(read()));
  await Bun.sleep(50);
 }
};

assert.equal(read().processAttachmentMode, "tree-with-attachments");
assert.equal(read().rebuildScopeMode, "fixed-retained");
if (environment.SEMIO_ATTACHMENT_PROOF_COMPETE === "yes") {
 const [claimed, nested, holder, independent] = process.argv.slice(2).map(Number);
 for (const pid of [claimed, nested, holder]) assert.equal(attachHostCapacityProcessV1(environment, pid!), false);
 assert.equal(attachHostCapacityProcessV1(environment, process.pid), true);
 assert.equal(attachHostCapacityProcessV1(environment, independent!), true);
 assert.deepEqual(read().attachments.map((root: {pid:number}) => root.pid), [process.pid, independent].sort((a,b) => a! - b!));
 console.log(JSON.stringify({overlappingClaimsRejected: 3, independentAndOwnAccepted: true}));
 process.exit(0);
}
assert.equal(attachHostCapacityProcessV1(environment, 4294967295), false);
assert.equal(attachHostCapacityProcessV1(environment, first!), true);
assert.equal(attachHostCapacityProcessV1(environment, second!), true);
assert.equal(attachHostCapacityProcessV1(environment, first!), true);
const attached = read().attachments;
assert.deepEqual(attached.map((root: {pid:number}) => root.pid), [first, second].sort((a,b) => a! - b!));
assert.ok(attached.every((root: {startMs:number; bootAtMs:number}) => root.startMs > 0 && root.bootAtMs > 0));
assert.equal(existsSync(join(directory, "grants", id + ".attached")), false);
await wait(() => read().observedMegabytes > 150);
const both = read().observedMegabytes;
const outcome = {id, attached, both, holder: read().pid};
const ready = environment.SEMIO_ATTACHMENT_PROOF_READY!;
writeFileSync(ready + ".tmp", JSON.stringify(outcome));
renameSync(ready + ".tmp", ready);
await wait(() => existsSync(environment.SEMIO_ATTACHMENT_PROOF_RELEASE!), 70000);
await wait(() => {
 const observed = read().observedMegabytes;
 return observed > 0 && observed <= both - 50;
});
const one = read().observedMegabytes;
assert.equal(attachHostCapacityProcessV1(environment, second!), false);
assert.equal(attachHostCapacityProcessV1(environment, first!), true);
assert.deepEqual(read().attachments.map((root: {pid:number}) => root.pid), [first]);
console.log(JSON.stringify({...outcome, one, retiredRootPruned: true}));
