import { readdir } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { assertFrameworkMembershipV1 } from "./capture-membership.mjs";

const workspace = resolve(process.argv[2] ?? process.cwd());
const fromWorkspace = path => pathToFileURL(resolve(workspace, path)).href;
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1 } = await import(fromWorkspace("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { playgroundSourceEntriesV1 } = await import(fromWorkspace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts"));
const cargo = await import(fromWorkspace("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts"));
const control = new AbortController();
const cancel = () => control.abort(new Error("GIS2D snapshot capture cancelled"));
process.once("SIGTERM", cancel);
process.once("SIGINT", cancel);

assertFrameworkMembershipV1(workspace, cargo);
const excluded = new Set(checkoutSnapshotProtocolV1().excludeRootEntries);
const entries = playgroundSourceEntriesV1(await readdir(workspace), excluded);
const snapshot = await captureCheckoutSnapshotV1({
  workspace,
  entries,
  omitGeneratedOutputLinks: true,
  signal: control.signal,
});
assertFrameworkMembershipV1(snapshot.root, cargo);
const current = playgroundSourceEntriesV1(await readdir(workspace), excluded);
if (JSON.stringify(entries) !== JSON.stringify(current)) {
  throw new Error("Playground source root entries changed during capture");
}

console.log(JSON.stringify({ kind: "gis2d-playground-cut-held", pid: process.pid, id: snapshot.id, digest: snapshot.digest, root: snapshot.root }));
await new Promise(resolve => {
  const timeout = setTimeout(resolve, 20 * 60 * 1000);
  control.signal.addEventListener("abort", () => { clearTimeout(timeout); resolve(); }, { once: true });
});
