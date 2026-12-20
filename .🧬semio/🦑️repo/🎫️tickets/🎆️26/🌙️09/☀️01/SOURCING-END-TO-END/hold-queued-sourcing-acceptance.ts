import { strict as assert } from "node:assert";
import { join } from "node:path";
import { sourcingAcceptanceCutV1 } from "./sourcing-acceptance-source.ts";

const workspace = process.cwd();
const repo = process.env.SEMIO_REPO_BINARY || "repo";
const [attempt, digest, memory = "4096", target = "playground", ...extra] = process.argv.slice(2);
assert.ok(!extra.length && /^[1-9][0-9]*$/u.test(memory) && Number.isSafeInteger(Number(memory)));
assert.ok(attempt && /^[a-z0-9][a-z0-9-]{0,47}$/.test(attempt));
assert.ok(target === "playground" || target === "hub");
assert.ok(sourcingAcceptanceCutV1(digest));
const processRoot = join(workspace, "🧰️framework/🔨️modules/🏃️process");
const { checkoutSnapshotBaseOfV1, checkoutSnapshotIdV1, withExistingCheckoutSnapshotV1 } = await import(join(processRoot, "🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { runOwnedCommand } = await import(join(processRoot, "🎛️owned-execution/🟦️.ts"));
const id = checkoutSnapshotIdV1(digest);
const source = join(checkoutSnapshotBaseOfV1(workspace, id), id);
const acceptance = target === "hub" ? ["launch-managed-sourcing-hub.ts", "start"] : ["launch-retained-sourcing-acceptance.ts"];

const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  await withExistingCheckoutSnapshotV1(workspace, source, stop.signal, async (held: { digest: string }) => {
    assert.equal(held.digest, digest);
    await runOwnedCommand(repo, ["capacity", "run", "--memory=" + memory, "--cpu=1", "--",
      repo, "tools", "exec", "--light", "bun", "--", join(import.meta.dir, acceptance[0]!), ...acceptance.slice(1), attempt, digest],
      workspace, "sourcing-acceptance-capacity", 0, { signal: stop.signal, output: { maximumBytes: 100_000_000, maximumLines: 1_000_000, stream: true } });
  });
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
