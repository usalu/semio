import assert from "node:assert/strict";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";
import {
  checkoutSnapshotBaseV1,
  withExistingCheckoutSnapshotV1,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [runId] = process.argv.slice(2);
assert(runId, "source capture receipt required");
const suppliedDigest = /^--digest=([0-9a-f]{64})$/u.exec(runId)?.[1];
assert(suppliedDigest || /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(runId), "provide the exact managed capture run ID or its emitted digest");
const workspace = process.cwd();
const record = join(workspace, ".cache", "f", "runs", runId);
const abort = new AbortController();
process.once("SIGINT", () => abort.abort());
process.once("SIGTERM", () => abort.abort());
const until = Date.now() + 60 * 60_000;
async function hold(digest: string) {
  const snapshot = join(checkoutSnapshotBaseV1(workspace), digest.slice(0, 12));
  await withExistingCheckoutSnapshotV1(workspace, snapshot, abort.signal, async held => {
    assert.equal(held.digest, digest);
    console.log("Retaining official build source", held.digest);
    await setTimeout(45 * 60_000, undefined, { signal: abort.signal });
  });
}

try {
  if (suppliedDigest) {
    await hold(suppliedDigest);
    process.exit(0);
  }
  while (Date.now() < until) {
    abort.signal.throwIfAborted();
    const run = await Bun.file(join(record, "run.json")).json();
    assert(String(run.command).includes("--capture-component-source"), "run must be an official site capture");
    const log = Bun.file(join(record, "output.log"));
    if (await log.exists()) {
      const tail = await log.slice(Math.max(0, log.size - 12_000)).text();
      const receipt = tail.split("\n").findLast(line => /^\{"version":1,"digest":"[0-9a-f]{64}"\}$/u.test(line.trim()));
      if (receipt) {
        const { digest } = JSON.parse(receipt);
        await hold(digest);
        process.exit(0);
      }
    }
    assert(run.state === "running", "official source capture ended without a receipt");
    await setTimeout(4_000, undefined, { signal: abort.signal });
  }
  throw Error("Official source receipt did not arrive within 60 minutes");
} catch (error) {
  if (!abort.signal.aborted) throw error;
}
