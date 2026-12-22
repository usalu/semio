import { strict as assert } from "node:assert";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const [digest, ...extra] = process.argv.slice(2);
assert.ok(digest && /^[a-f0-9]{64}$/u.test(digest) && extra.length === 0, "Provide one exact Sourcing source-cut digest");
const { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, withExistingCheckoutSnapshotV1 } = await import(pathToFileURL(join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const id = checkoutSnapshotIdV1(digest);
const root = join(checkoutSnapshotBaseV1(workspace), id);
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());
await withExistingCheckoutSnapshotV1(workspace, root, stop.signal, async snapshot => {
  assert.equal(snapshot.digest, digest);
  stop.signal.throwIfAborted();
  console.log(`Held ${snapshot.digest} at ${snapshot.root}`);
  const idle = setInterval(() => {}, 60_000);
  try {
    await new Promise<void>(resolve => stop.signal.addEventListener("abort", () => resolve(), { once: true }));
  } finally {
    clearInterval(idle);
  }
});
