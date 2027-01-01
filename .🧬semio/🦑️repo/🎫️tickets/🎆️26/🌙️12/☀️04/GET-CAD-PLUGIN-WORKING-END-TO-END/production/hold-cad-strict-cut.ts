import assert from "node:assert/strict";
import { inspectCadAppChannelRoot } from "./preflight-cad-app-channel.mjs";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

const workspace = process.cwd();
const intake = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot");
const { withCheckoutSnapshotV1 } = await import(resolve(intake, "🟦️.ts"));
const { settleSnapshotCargoLocksV1 } = await import(resolve(intake, "🔒️lock-settle/🟦️.ts"));
const { selection } = JSON.parse(readFileSync(resolve(process.argv[2], ".snapshot.json"), "utf8"));
const catalogue = JSON.parse(readFileSync(resolve(import.meta.dir, "cad-release-components.json"), "utf8"));
const manifests = Object.entries(catalogue).map(([id, row]) => id === "cad" ? "🌎️hub/Cargo.toml" : dirname(row.owner) + "/Cargo.toml");
const lifetime = new AbortController();
const stop = () => lifetime.abort();
const expiry = setTimeout(stop, 3600000);
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

try {
  const liveChannel = await inspectCadAppChannelRoot(workspace, workspace);
  assert.deepEqual(liveChannel.diagnostics, [], "Live app-channel must agree before CAD source capture");
  await withCheckoutSnapshotV1({
    workspace,
    entries: selection.entries,
    omitGeneratedOutputs: selection.omitGeneratedOutputs,
    signal: lifetime.signal,
    onEvent: console.log,
    settle: input => settleSnapshotCargoLocksV1({
      ...input,
      strict: true,
      concurrency: 1,
      memo: false,
      scope: { manifests, workspaceManifest: (_stage, manifest) => manifest, unresolved: "refuse" },
    }),
  }, async snapshot => {
    const frozenChannel = await inspectCadAppChannelRoot(workspace, snapshot.root, snapshot.digest);
    assert.deepEqual(frozenChannel.diagnostics, [], "Frozen app-channel must agree before CAD source admission");
    console.log("CAD strict workspace source cut", snapshot.root, snapshot.digest);
    await new Promise(resolve => {
      if (lifetime.signal.aborted) resolve();
      else lifetime.signal.addEventListener("abort", resolve, { once: true });
    });
  });
} finally {
  clearTimeout(expiry);
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
