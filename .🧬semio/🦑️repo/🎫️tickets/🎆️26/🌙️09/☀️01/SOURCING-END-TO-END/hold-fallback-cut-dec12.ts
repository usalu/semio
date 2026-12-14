import { strict as assert } from "node:assert";
import { join } from "node:path";

const workspace = process.cwd();
const root = "/Users/ueli/.lv/o/3f08/c/43ef7da00fdb";
const digest = "43ef7da00fdb1e1dd904b2dcc10679b5b655afdd0f269eb08ac6ed0f36686228";
const { withExistingCheckoutSnapshotV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
await withExistingCheckoutSnapshotV1(workspace, root, stop.signal, async snapshot => {
  assert.equal(snapshot.digest, digest);
  console.log(`Held ${snapshot.digest} at ${snapshot.root}`);
  const idle = setInterval(() => {}, 60_000);
  try {
    while (!stop.signal.aborted) await Bun.sleep(2000);
  } finally {
    clearInterval(idle);
  }
});
