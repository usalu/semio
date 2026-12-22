import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { assertSourcingLoanLocks, assertSourcingLoanManifest } from "./assert-sourcing-cargo-edges.ts";

const workspace = process.cwd();
const processRoot = "🧰️framework/🔨️modules/🏃️process";
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const cutModule = join(workspace, library, "🎛️commands/🛠️dev/📸️cut");
const load = (...parts: string[]) => import(pathToFileURL(join(...parts)).href);
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1 } = await load(workspace, processRoot, "🏗️build/📸️checkout-snapshot/🟦️.ts");
const { settleSnapshotCargoLocksV1 } = await load(workspace, processRoot, "🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts");
const { playgroundSourceEntriesV1 } = await load(cutModule, "🔤️entries/🟦️.ts");
const { isJavascriptDependencyStageLinkV1 } = await load(cutModule, "🔗️dependency-stage/🟦️.ts");
const { repositoryCachePartitionRootDataV1 } = await load(workspace, library, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
const { runOwnedCommand } = await load(workspace, processRoot, "🎛️owned-execution/🟦️.ts");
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
      if (!/\bwithReadyRetainedHubReceiptV1\(host,\s*run,\s*actualPhase,\s*expected,/u.test(owner) || !/\bwithReadyRetainedHubReceiptV1\(host,\s*run,\s*phase,\s*expected,/u.test(owner) || !/\bconst\s+published\s*=\s*await withRetainedMaterializedTrustedCatalogBundleV1\(/u.test(owner) || !/\bserveQualified\(host,\s*context,\s*context\.control,\s*published\)/u.test(owner)) {
        throw Error("Staged Hub owner does not carry its publication into retained readiness");
      }
      const readiness = await readFile(join(input.stage, "🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/🟦️.ts"), "utf8");
      if (!/\bcurrent\.generationId\s*!==\s*expected\.generationId\b/u.test(readiness) || !/\bcurrent\.currentSha256\s*!==\s*expected\.currentSha256\b/u.test(readiness)) {
        throw Error("Staged Hub readiness is missing the exact publication check");
      }
      const publicationRoot = join(input.stage, "🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication");
      const [publisher, materialization] = await Promise.all([
        readFile(join(publicationRoot, "🟦️.ts"), "utf8"),
        readFile(join(publicationRoot, "🧱️materialized-bundle/🟦️.ts"), "utf8"),
      ]);
      if (!/\bonPublished\?\.\(published\)/u.test(publisher) || !/\breturn published;/u.test(materialization)) {
        throw Error("Staged Hub producer does not return the committed publication evidence");
      }
      const componentPass = join(input.stage, processRoot, "📦️artifacts/🏗️native-build/🧩️component-pass");
      const driver = await readFile(join(componentPass, "🟦️.ts"), "utf8");
      if (!/\bnew CargoProvenanceGateV1\(/u.test(driver) || !/\bprovenanceGate\.acquire\("producer"/u.test(driver)) {
        throw Error("Staged component driver is missing shared Cargo provenance custody");
      }
      await readFile(join(componentPass, "🔒️provenance-gate/🟦️.ts"), "utf8");
      const vite = await readFile(join(input.stage, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts"), "utf8");
      if (!/\blinkedHubModuleRouteV1\(/u.test(vite) || !/\.\.\.linkedHubGuards\b/u.test(vite)) {
        throw Error("Staged Vite builder does not install the linked Hub module guard");
      }
      await runOwnedCommand(process.execPath, [fileURLToPath(new URL("./audit-emitter-source.ts", import.meta.url)), input.stage], workspace, "Sourcing emitter source preflight", 120_000, { signal: input.signal, output: { maximumBytes: 65_536, maximumLines: 500, stream: true } });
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
