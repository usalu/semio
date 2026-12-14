import { strict as assert } from "node:assert";
import { join } from "node:path";

const workspace = process.cwd();
const root = "/Users/ueli/.lv/o/3f08/c/8c8aeb089d9a";
const digest = "8c8aeb089d9a61c46b86666626fc0a2a7e0691460c8b9eebb8e05af52c311a3b";
const { withExistingCheckoutSnapshotV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
await withExistingCheckoutSnapshotV1(workspace, root, stop.signal, async snapshot => {
  assert.equal(snapshot.digest, digest);
  console.log(`Held ${snapshot.digest} at ${snapshot.root}`);
  await new Promise<void>(resolve => stop.signal.addEventListener("abort", () => resolve(), { once: true }));
});
