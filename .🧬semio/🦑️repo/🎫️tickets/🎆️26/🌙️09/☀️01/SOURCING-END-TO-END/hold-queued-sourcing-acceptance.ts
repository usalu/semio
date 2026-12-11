import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { sourcingAcceptanceCutV1 } from "./sourcing-acceptance-source.ts";

const workspace = process.cwd();
const [attempt, digest, memory = "4096", ...extra] = process.argv.slice(2);
assert.ok(!extra.length && /^[1-9][0-9]*$/u.test(memory) && Number.isSafeInteger(Number(memory)));
assert.ok(attempt && /^[a-z0-9][a-z0-9-]{0,47}$/.test(attempt));
assert.ok(sourcingAcceptanceCutV1(digest));
const processRoot = join(workspace, "🧰️framework/🔨️modules/🏃️process");
const { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, checkoutSnapshotProtocolV1, holdCheckoutSnapshotV1 } = await import(join(processRoot, "🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { runOwnedCommand } = await import(join(processRoot, "🎛️owned-execution/🟦️.ts"));
const id = checkoutSnapshotIdV1(digest);
await holdCheckoutSnapshotV1(workspace, id);
const receiptPath = join(checkoutSnapshotBaseV1(workspace), id, checkoutSnapshotProtocolV1().receiptName);
const receipt = JSON.parse(await readFile(receiptPath, "utf8"));
assert.equal(receipt.digest, digest);
assert.equal(receipt.origin, workspace);

const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  await runOwnedCommand("repo", ["capacity", "run", "--memory=" + memory, "--cpu=1", "--",
    "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "launch-retained-sourcing-acceptance.ts"), attempt, digest],
    workspace, "sourcing-acceptance-capacity", 0, { signal: stop.signal });
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
