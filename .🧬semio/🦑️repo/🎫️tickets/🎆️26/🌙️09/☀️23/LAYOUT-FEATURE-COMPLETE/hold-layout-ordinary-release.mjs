/** 📌️ Retains the exact full Layout source for the ordinary release route. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const digest = process.argv[2];
assert.match(digest, /^[0-9a-f]{64}$/u);
const source = JSON.parse(await readFile(join(import.meta.dir, "🗑️generated/layout-current-source.json"), "utf8"));
assert.equal(source.digest, digest);
const abort = new AbortController();
const stop = () => abort.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  await withExistingCheckoutSnapshotV1(process.cwd(), source.root, abort.signal, async snapshot => {
    assert.equal(snapshot.digest, digest);
    console.log(JSON.stringify({ root: snapshot.root, digest }));
    await delay(2_147_483_647, undefined, { signal: abort.signal });
  });
} catch (error) {
  if (!abort.signal.aborted) throw error;
} finally {
  process.off("SIGINT", stop);
  process.off("SIGTERM", stop);
}
