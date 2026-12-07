import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { execFile } from "node:child_process";
import { readFile, readdir } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const processBuild = join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build");
const repoLibrary = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const repoCommands = join(repoLibrary, "🎛️commands");
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1, checkoutSnapshotProvesV1 } = await import(join(processBuild, "📸️checkout-snapshot/🟦️.ts"));
const { playgroundSourceEntriesV1 } = await import(join(repoCommands, "🛠️dev/📸️cut/🔤️entries/🟦️.ts"));
const { isJavascriptDependencyStageLinkV1 } = await import(join(repoCommands, "🛠️dev/📸️cut/🔗️dependency-stage/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(repoLibrary, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));
const dependencyRoot = repositoryCachePartitionRootDataV1(workspace, "dependencies");
const omitGeneratedDependencyBindingLink = (path: string) => isJavascriptDependencyStageLinkV1(workspace, dependencyRoot, path);
const ingress = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs";
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const signal = AbortSignal.timeout(12 * 60_000);
const excluded = new Set(checkoutSnapshotProtocolV1().excludeRootEntries);
const rootEntries = async () => playgroundSourceEntriesV1(await readdir(workspace), excluded);
const options = process.argv.slice(2);
assert.ok(options.length === 0 || (options.length === 1 && options[0] === "--settle-sourcing-locks"));
const settle = options.length === 0 ? false : await (async () => {
  const { settleSnapshotCargoLocksV1, stagedCargoLockEnsurerV1 } = await import(join(processBuild, "📸️checkout-snapshot/🔒️lock-settle/🟦️.ts"));
  const manifests = JSON.parse(await readFile(join(import.meta.dir,"sourcing-lock-targets.json"),"utf8")).map((target:{manifest:string})=>target.manifest);
  const environment = { ...process.env, CARGO_NET_OFFLINE:"true", RUSTC:"rustc", CARGO_BUILD_RUSTC:"rustc", RUSTC_WRAPPER:"", RUSTC_WORKSPACE_WRAPPER:"", CARGO_BUILD_RUSTC_WRAPPER:"", CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:"" };
  const ensure = stagedCargoLockEnsurerV1((args: readonly string[], _stageCwd: string, operation: AbortSignal) =>
    new Promise((accept, reject) => execFile("repo", ["tools", "exec", "--light", "cargo", "--", ...args], {cwd:workspace,env:environment,signal:operation,maxBuffer:16_777_216,windowsHide:true}, (error, stdout, stderr) => {
      if (operation.aborted) return reject(operation.reason);
      if (error && typeof error.code !== "number") return reject(error);
      accept({ status:error?.code ?? 0, stdout, stderr });
    })));
  return (input: { stage:string; files:readonly string[]; signal:AbortSignal; onEvent?:(line:string)=>void }) => {
    for (const manifest of manifests) {
      assert.ok(input.files.includes(manifest) && input.files.includes(manifest.replace(/Cargo\.toml$/u,"Cargo.lock")), "Exact staged lock owners required");
    }
    return settleSnapshotCargoLocksV1({ ...input, ensure, strict:true, scope:{ manifests,workspaceManifest:(_stage:string,manifest:string)=>manifest } });
  };
})();
const cut = await (async () => {
  for (let attempt = 1; attempt <= 4; attempt++) {
    const entries = await rootEntries();
    const captured = await captureCheckoutSnapshotV1({ workspace, entries, signal, omitGeneratedOutputLinks: true, omitGeneratedDependencyBindingLink, settle, onEvent: console.error });
    if (JSON.stringify(await rootEntries()) === JSON.stringify(entries)) return captured;
    signal.throwIfAborted();
    console.error("Playground root entries changed during source capture", { attempt });
  }
  throw Error("Stable playground root entries required");
})();
const commandIngress = hash(await readFile(join(cut.root, ingress)));
const liveCommandIngress = hash(await readFile(join(workspace, ingress)));
assert.equal(commandIngress, liveCommandIngress);
assert.deepEqual(await checkoutSnapshotProvesV1(cut.root, [[ingress,commandIngress]]), { proved: 1, missing: [], differing: [] });
console.log(JSON.stringify({ root:cut.root, digest:cut.digest, files:cut.files, commandIngress }));
