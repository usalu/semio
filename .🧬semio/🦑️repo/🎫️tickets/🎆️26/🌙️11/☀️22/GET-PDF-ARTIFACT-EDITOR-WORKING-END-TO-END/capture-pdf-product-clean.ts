import { lstat, readdir, readFile, readlink, realpath, stat, writeFile } from "node:fs/promises";
import { dirname, join, resolve, sep } from "node:path";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";

const lockRoots = ["", "🌎️hub", "🧰️framework"] as const;
const manifests = lockRoots.map(root => root ? root + "/Cargo.toml" : "Cargo.toml");
const paths = ["🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"] as const;

/** 📸️ Holds an exact source cut for PDF products or retained script execution. */
async function capturePdfProductCut(workspaceArgument: string, readyArgument: string, ticketArgument: string, runtimeOnly: boolean): Promise<void> {
  const [workspace, runtime, ticket] = await Promise.all([realpath(workspaceArgument), realpath(process.cwd()), realpath(ticketArgument)]);
  const output = await realpath(join(ticket, "🗑️generated"));
  const ready = join(output, readyArgument);
  if (!/^pdf-product-cut-[a-z0-9-]+\.json$/u.test(readyArgument) || dirname(ready) !== output || ready.length > 256) throw Error("Exact bounded product-cut output filename required");
  if (runtime === workspace) throw Error("Managed short runtime required");
  const load = (path: string) => import(pathToFileURL(join(runtime, path)).href);
  const [snapshot, sourceEntries, links, cache] = await Promise.all([
    load(join(paths[0], "🟦️.ts")),
    load(join(paths[1], "🎛️commands", "🛠️dev", "📸️cut", "🔤️entries", "🟦️.ts")),
    load(join(paths[1], "🎛️commands", "🛠️dev", "📸️cut", "🔗️dependency-stage", "🟦️.ts")),
    load(join(paths[1], "⚡️caching", "💾️storage", "🔒️enforcement", "📦️budget", "📂️paths", "🟦️.ts")),
  ]);
  const dependencyRoot = cache.repositoryCachePartitionRootDataV1(workspace, "dependencies");
  const cargo = runtimeOnly ? undefined : await Promise.all([
    load(join(paths[0], "🔒️lock-settle", "🟦️.ts")),
    load(join(paths[1], "🗂️workspaces", "🦀️cargo", "🟦️.ts")),
    load(join(paths[1], "⚡️caching", "💾️storage", "🔒️enforcement", "🏗️compiler", "📍️layout", "🟦️.ts")),
  ]);
  if (cargo) {
    const rustRoot = cache.repositoryCachePartitionRootDataV1(workspace, "rust");
    const cargoHome = cargo[2].repositoryCompilerLayoutV1(rustRoot, "prototype").homeDirectory;
    if (!(await stat(join(cargoHome, "registry", "index"))).isDirectory()) throw Error("Managed Cargo registry required");
    process.env.CARGO_HOME = cargoHome;
    process.env.RUSTC = "rustc";
    process.env.RUSTC_WRAPPER = "";
    process.env.RUSTC_WORKSPACE_WRAPPER = "";
  }
  const stop = new AbortController();
  const abort = () => stop.abort();
  process.once("SIGINT", abort).once("SIGTERM", abort);

  const generatedBindingRoots = async (names: readonly string[]): Promise<ReadonlySet<string>> => {
    const generated = new Set<string>();
    for (const name of names.filter(entry => /^\.p[a-f0-9]{8}$/u.test(entry))) {
      const root = join(workspace, name), intentPath = join(root, "i");
      try {
        const [directory, marker] = await Promise.all([lstat(root), lstat(intentPath)]);
        if (!directory.isDirectory() || !marker.isFile() || marker.isSymbolicLink() || marker.size > 4096) continue;
        const bytes = await readFile(intentPath), intent = JSON.parse(bytes.toString("utf8"));
        const digest = createHash("sha256").update(bytes).digest("hex");
        if (name === ".p" + digest.slice(0, 8) && intent.version === 1 && intent.purpose === "preserve-current-source-endpoint" && intent.kind === "directory" && intent.sourceDirectory === join(workspace, "node_modules")) generated.add(name);
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT" && !(error instanceof SyntaxError)) throw error;
      }
    }
    return generated;
  };
  const discover = async () => {
    const names = await readdir(workspace);
    return sourceEntries.playgroundSourceEntriesV1(names, new Set(snapshot.checkoutSnapshotProtocolV1().excludeRootEntries), await generatedBindingRoots(names));
  };
  const entries = await discover();
  try {
    await snapshot.withCheckoutSnapshotV1({
      workspace,
      entries,
      churn: "tolerant",
      omitGeneratedOutputs: true,
      omitGeneratedDependencyBindingLink: (path: string) => links.isJavascriptDependencyStageLinkV1(workspace, dependencyRoot, path),
      signal: stop.signal,
      onEvent: console.log,
      settle: cargo ? async (input: { stage: string; files: readonly string[]; signal: AbortSignal; onEvent?: (line: string) => void }) => {
        const [locks, workspaces] = cargo;
        const pdfBuild = await readFile(join(input.stage, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/build.rs"), "utf8");
        if (!["wasm32-wasip2", "--strip-all", "--keep-section=producers", "--keep-section=target_features"].every(expected => pdfBuild.includes(expected))) throw Error("Exact bounded PDF linker policy required in the captured source");
        const owners = workspaces.discoverCargoWorkspaces(input.stage);
        const changedManifests: string[] = [];
        for (const manifest of manifests) {
          input.signal.throwIfAborted();
          const owner = workspaces.cargoWorkspaceForManifest(input.stage, manifest);
          if (owner.manifest !== manifest) throw Error("Exact staged Cargo workspace required");
          if (workspaces.publishSelectedCargoWorkspaceMembershipV1(input.stage, owner, "write", owners)) changedManifests.push(manifest);
          workspaces.publishSelectedCargoWorkspaceMembershipV1(input.stage, owner, "check", owners);
          console.log(JSON.stringify({ verifiedCargoMembership: manifest, discoveredWorkspaces: owners.length }));
        }
        const scope = { manifests, workspaceManifest: (_stage: string, manifest: string) => manifest };
        const selected = await locks.scopedSnapshotLockRootsV1({ ...input, ...scope });
        if (JSON.stringify(selected) !== JSON.stringify([...lockRoots].sort())) throw Error("Exact scoped Cargo lock roster required");
        const changed = await locks.settleSnapshotCargoLocksV1({ ...input, scope, language: "en", strict: true, concurrency: 1 });
        console.log(JSON.stringify({ requiredLocks: manifests, changed, changedManifests }));
        return [...changedManifests, ...changed];
      } : false,
    }, async (cut: { digest: string; root: string; origin: string }) => {
      if (cut.origin !== workspace || JSON.stringify(entries) !== JSON.stringify(await discover())) throw Error("Workspace root entries changed during source capture");
      const root = await realpath(cut.root);
      const ledger = await readFile(join(root, snapshot.checkoutSnapshotProtocolV1().rowsName), "utf8");
      for (const row of ledger.split("\n")) {
        const [kind, path] = row.split("\t");
        if (kind !== "l" || path.split("/").includes("node_modules")) continue;
        const candidate = join(root, path);
        const target = await readlink(candidate);
        if (!resolve(dirname(candidate), target).startsWith(root + sep)) throw Error(`Captured source link escapes the held cut: ${path}`);
      }
      const result = JSON.stringify({ digest: cut.digest, root, workspace, pid: process.pid });
      await writeFile(ready, result + "\n", { flag: "wx" });
      console.log(result);
      const deadline = setTimeout(abort, 21_600_000);
      try {
        if (!stop.signal.aborted) await new Promise<void>(done => stop.signal.addEventListener("abort", () => done(), { once: true }));
      } finally { clearTimeout(deadline); }
    });
  } finally { process.removeListener("SIGINT", abort).removeListener("SIGTERM", abort); }
}

const [workspace, ready, ticket, mode, ...extra] = process.argv.slice(1);
if (!workspace || !ready || !ticket || extra.length || (mode !== undefined && mode !== "--runtime-only")) throw Error("Provide the original workspace, product-cut output filename, ticket and optional --runtime-only");
await capturePdfProductCut(workspace, ready, ticket, mode === "--runtime-only");
