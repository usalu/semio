import { strict as assert } from "node:assert";
import { basename, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { rm } from "node:fs/promises";

const workspace = "/Users/ueli/Documents/semio";
const state = resolve(workspace, ".cache");
const source = resolve(state, "s/39f84ab49368");
const id = basename(source), lane = "pd0c3ed", cache = resolve(state, "b/r/m/u");
const load = (path: string) => import(pathToFileURL(resolve(workspace,path)).href);
const { holdCheckoutSnapshotV1, requireCheckoutSnapshotRootV1, checkoutSnapshotBaseV1 } = await load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const { holdLaneV1, readLaneV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts");
const receipt = await requireCheckoutSnapshotRootV1(source,workspace);
assert.equal(receipt.digest,"39f84ab493685a165c63d6aeab46818d4d8d62d6ad86cfaaf2a74482bff46ccc");
assert.equal(receipt.files,173135);
await holdCheckoutSnapshotV1(workspace,id,state);
const file = resolve(checkoutSnapshotBaseV1(workspace,state),".holders",id,String(process.pid));
const keepLane = () => {
  const now=Date.now();
  assert(holdLaneV1(cache,lane,now),"Could not hold stdio cargo lane");
  const until=readLaneV1(cache,lane)?.holdUntilMs ?? 0;
  assert(until>now,"Stdio cargo lane hold was not recorded");
  return until;
};
try {
  assert.deepEqual(await requireCheckoutSnapshotRootV1(source,workspace),receipt);
  console.log(JSON.stringify({ pid:process.pid, source, digest:receipt.digest, lane, holdUntilMs:keepLane(), file }));
  await new Promise<void>((done,fail) => {
    const interval=setInterval(() => {
      try { keepLane(); } catch(error) { clearInterval(interval); fail(error); }
    },60000);
    const stop=()=>{clearInterval(interval);done();};
    process.once("SIGINT",stop);
    process.once("SIGTERM",stop);
  });
} finally {
  await rm(file,{force:true});
}
