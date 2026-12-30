/** 🧾️ Retains the exact Layout guest after moving the conformance bridge out of the release crate. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withProjectedCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace = process.cwd();
const sourceDigest = "89c8c794898244aeb9e122f074b33337598ceeb9b1a9bf6c895c1e19c8e528a9";
const sourceRoot = "/Users/ueli/.l/3f08/c/89c8c7948982";
const amendments = JSON.parse(await readFile(new URL("./layout-conformance-projection.json", import.meta.url), "utf8"));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const amendmentBytes = new Map(await Promise.all(amendments.map(async ({path, before, after}) => {
  const [retained, changed] = await Promise.all([readFile(resolve(sourceRoot, path)), readFile(resolve(workspace, path))]);
  assert.equal(sha(retained), before, path);
  assert.equal(sha(changed), after, path);
  return [path, changed];
})));

const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  await withProjectedCheckoutSnapshotV1({workspace, sourceDigest, signal: controller.signal, amendments, amendmentBytes}, async snapshot => {
    console.log(`Pinned conformance-separated Layout guest ${snapshot.digest} ${snapshot.root}`);
    await delay(2_147_483_647, undefined, {signal: controller.signal});
  });
} catch (error) {
  if (!controller.signal.aborted) throw error;
} finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
