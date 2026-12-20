import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { assertSourcingLoanLocks, assertSourcingLoanManifest } from "./assert-sourcing-cargo-edges.ts";

const workspace = process.cwd();
const processRoot = "🧰️framework/🔨️modules/🏃️process";
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const cutModule = join(workspace, library, "🎛️commands/🛠️dev/📸️cut");
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1 } = await import(join(workspace, processRoot, "🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { settleSnapshotCargoLocksV1 } = await import(join(workspace, processRoot, "🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts"));
const { playgroundSourceEntriesV1 } = await import(join(cutModule, "🔤️entries/🟦️.ts"));
const { isJavascriptDependencyStageLinkV1 } = await import(join(cutModule, "🔗️dependency-stage/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(workspace, library, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));
const { runOwnedCommand } = await import(join(workspace, processRoot, "🎛️owned-execution/🟦️.ts"));
const dependencies = repositoryCachePartitionRootDataV1(workspace, "dependencies");
const entries = playgroundSourceEntriesV1(await readdir(workspace), new Set(checkoutSnapshotProtocolV1().excludeRootEntries));
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

try {
  const snapshot = await captureCheckoutSnapshotV1({
    workspace,
    entries,
    churn: "tolerant",
    omitGeneratedOutputs: true,
    omitGeneratedDependencyBindingLink: (path: string) => isJavascriptDependencyStageLinkV1(workspace, dependencies, path),
    signal: controller.signal,
    onEvent: (line: string) => console.log(line),
    settle: async (input: { stage: string; files: readonly string[]; signal: AbortSignal; onEvent?: (text: string) => void }) => {
      await assertSourcingLoanManifest(input.stage);
      const owner = await readFile(join(input.stage, "🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts"), "utf8");
      if (!/\bwithReadyRetainedHubReceiptV1\(host,\s*run,/u.test(owner) || !/\bconsole\.log\(RETAINED_HUB_READY_PREFIX_V1\s*\+/u.test(owner)) {
        throw Error("Staged Hub owner does not emit the managed retained readiness receipt");
      }
      const vite = await readFile(join(input.stage, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts"), "utf8");
      if (!/\blinkedHubModuleRouteV1\(/u.test(vite) || !/\.\.\.linkedHubGuards\b/u.test(vite)) {
        throw Error("Staged Vite builder does not install the linked Hub module guard");
      }
      await runOwnedCommand(process.execPath, [join(import.meta.dir, "audit-emitter-source.ts"), input.stage], workspace, "Sourcing emitter source preflight", 120_000, { signal: input.signal, output: { maximumBytes: 65_536, maximumLines: 500, stream: true } });
      const changed = await settleSnapshotCargoLocksV1(input);
      await assertSourcingLoanLocks(input.stage);
      return changed;
    },
  });
  console.log(JSON.stringify({ root: snapshot.root, digest: snapshot.digest, files: snapshot.files }));
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
