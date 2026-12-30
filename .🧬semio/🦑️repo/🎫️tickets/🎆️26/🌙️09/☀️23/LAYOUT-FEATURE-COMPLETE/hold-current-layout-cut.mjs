/** 📌️ Holds the complete Layout cut with the validated model source boundary. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const workspace = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const root = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any";
const sourceDigest = "de93444634219f6a9981519e180587fbf911cbdc73efcf5c63e335b2494385d8";
const paths = ["🧬️schema/🧺️groups/🦀️.rs", "✏️editor/🎮️commands/🧺️selection-scope/🦀️.rs",
  "✏️editor/🎮️commands/🧺️selection-scope/🧪️tests/🔬️unit/🦀️.rs"].map(path => join(root, path));
const projection = await import(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const base = join(projection.checkoutSnapshotBaseV1(workspace), projection.checkoutSnapshotIdV1(sourceDigest));
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const amendmentBytes = new Map(), amendments = [];
for (const path of paths) {
  const [before, after] = await Promise.all([readFile(join(base, path)), readFile(join(workspace, path))]);
  if (before.equals(after)) continue;
  amendmentBytes.set(path, after);
  amendments.push({ path, before: sha(before), after: sha(after) });
}
assert.equal(amendments.length, 2, "Only the model and command source moved after the cut");
const abort = new AbortController();
const stop = () => abort.abort();
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
try {
  await projection.withProjectedCheckoutSnapshotV1({
    workspace, sourceDigest, amendments, amendmentBytes, signal: abort.signal,
    onProgress: event => console.log(event.text),
  }, async snapshot => {
    const folder = join(ticket, "🗑️generated");
    const result = { root: snapshot.root, digest: snapshot.digest, sourceDigest, amendments };
    await mkdir(folder, { recursive: true });
    await writeFile(join(folder, "layout-verified-current-source.json"), JSON.stringify(result, null, 2) + "\n", { flag: "wx" });
    console.log(JSON.stringify(result));
    await delay(2_147_483_647, undefined, { signal: abort.signal });
  });
} catch (error) {
  if (!abort.signal.aborted) throw error;
} finally {
  process.off("SIGTERM", stop);
  process.off("SIGINT", stop);
}
