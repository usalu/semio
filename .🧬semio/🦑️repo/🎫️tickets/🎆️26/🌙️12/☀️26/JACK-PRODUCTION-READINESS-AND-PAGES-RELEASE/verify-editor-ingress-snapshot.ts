import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { checkoutSnapshotProvesV1, withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import pins from "./editor-ingress-release-pins.json" with { type: "json" };
import provenance from "./editor-snapshot-provenance-v2.json" with { type: "json" };

const [root, expected, mode, ...extra] = process.argv.slice(2);
assert.ok((mode === undefined || mode === "--cancellation") && !extra.length);
assert.ok(root && isAbsolute(root), "Pass the descriptor's absolute captured checkout root");
assert.match(expected ?? "", mode ? /^[0-9a-f]{64}$/u : /^(?:[0-9a-f]{12}|[0-9a-f]{64})$/u);
const signal = new AbortController().signal;
const owners = mode ? [...pins, ...provenance.cancellationOwners] : pins;
await withExistingCheckoutSnapshotV1(process.cwd(), root, signal, async snapshot => {
  assert.ok(snapshot.digest.startsWith(expected), "Descriptor capture identity differs");
  const checks = await Promise.all(owners.map(async ({ path, sha256 }) => {
    const observed = createHash("sha256").update(await readFile(join(snapshot.root, path))).digest("hex");
    return { path, expected: sha256, observed };
  }));
  const ledger = await checkoutSnapshotProvesV1(snapshot.root, checks.map(row => [row.path, row.observed]));
  assert.equal(ledger.proved, checks.length, "Observed source must match the capture ledger");
  assert.deepEqual(ledger.missing, []);
  assert.deepEqual(ledger.differing, []);
  console.log(JSON.stringify({ root: snapshot.root, digest: snapshot.digest, checks }));
  assert.ok(checks.every(row => row.observed === row.expected), "The capture missed pinned release owners");
});
