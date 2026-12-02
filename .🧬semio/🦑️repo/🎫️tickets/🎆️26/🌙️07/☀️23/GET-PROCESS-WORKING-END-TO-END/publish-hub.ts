/** 🌐️ Publishes a locally built Process component beside the other browser prototype modules. */
import { copyFileSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { browserSupportSha256, bundleSha256, fileSha256, sha } from "./publication-assets";
const T = import.meta.dir;
const R = resolve(T, "../../../../../../..");
const F = `${R}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`;
const { SHARD_WORKER_FILE } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts`).href);
const { PLUGIN_HOST_SHIM_FILE } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts`).href);
const { PREVIEW2_VENDOR_RELATIVE } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🕸️imports/🟦️.ts`).href);
const { encodeComponentReceiptV1, readComponentReceiptV1, rustToolchainIdentityFromVersionV1 } = await import(pathToFileURL(`${F}/🖨️describe/🏷️component-receipt/🟦️.ts`).href);
const { COMPONENT_RECEIPT_FILE: receiptFile, ITERATE_COMPONENT_MAX_BYTES } = await import(pathToFileURL(`${F}/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts`).href);
const { COMPONENT_SOURCES_FILE, componentSourcesV1, encodeComponentSourcesV1, readComponentSourceVerdictV1 } = await import(pathToFileURL(`${F}/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts`).href);
const { MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY } = await import(pathToFileURL(`${F}/📇️registry/📦️deployment/🟦️.ts`).href);
const root = `${R}/.cache/b/p/m/browser/prototype/modules`;
const vendorPath = join(root, PREVIEW2_VENDOR_RELATIVE);
const shardPath = join(root, MODULE_SHARD_DIRECTORY);
const workerPath = join(shardPath, SHARD_WORKER_FILE);
const pluginId = process.argv[2] ?? "process";
const hub = pluginId === "process"
  ? { pluginId, packageId: "semio:process", packageName: "semio-hub-process-component", directoryName: "🏭️process", workspace: "🌎️hub", manifest: "🧩️compositions/🏭️process/🧩️component/📦️packages/🦀️rust/Cargo.toml" }
  : pluginId === "process-extension-robotic"
    ? { pluginId, packageId: "semio:process-extension-robotic", packageName: "semio-s-plugin-process-robotic-component", directoryName: "🤖️process-extension-robotic", workspace: "✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic", manifest: "🧩️component/📦️packages/🦀️rust/Cargo.toml" }
    : undefined;
if (!hub) throw new Error(`Unknown Process component: ${pluginId}`);
const base = hub.packageName.replaceAll("-", "_"), wasmOut = `${base}.wasm`;
const generated = join(T, "🗑️generated");
const sourceReceipt = join(generated, "acceptance-source.json");
const sourceSnapshot = existsSync(sourceReceipt) ? JSON.parse(readFileSync(sourceReceipt, "utf8")) : undefined;
if (sourceSnapshot !== undefined && (!sourceSnapshot || typeof sourceSnapshot !== "object" ||
    sourceSnapshot.consistent !== true || sourceSnapshot.liveRoot !== R ||
    typeof sourceSnapshot.snapshotRoot !== "string" || sourceSnapshot.snapshotRoot === R ||
    !/^sha256:[a-f0-9]{64}$/u.test(sourceSnapshot.digest) || !statSync(sourceSnapshot.snapshotRoot).isDirectory())) {
  throw new Error("Invalid Process acceptance source snapshot");
}
const sourceRoot: string = sourceSnapshot?.snapshotRoot ?? R;
const sourceDigest: string = sourceSnapshot?.digest ?? "live";
const target = join(generated, "native/target/wasm32-wasip2/wasm-prototype");
const rawWasm = join(target, wasmOut);
const buildStart = `${rawWasm}.build-start`;
const work = join(generated, "modwork", hub.pluginId);
const wasm = join(work, wasmOut);
const observationPath = join(work, "provenance.json");
const live = join(root, hub.directoryName);
const rawWasmInfo = statSync(rawWasm);
const buildStartedAtMs = statSync(buildStart, { throwIfNoEntry: false })?.mtimeMs;
if (buildStartedAtMs === undefined || buildStartedAtMs >= rawWasmInfo.mtimeMs ||
    readFileSync(buildStart, "utf8").trim() !== sourceDigest) {
  throw new Error(`Rebuild ${pluginId} to record when Cargo began compiling its inputs`);
}
const rawWasmSha256 = await fileSha256(rawWasm);
if (process.argv[3] === "--verify") {
  const receipt = readComponentReceiptV1(join(live, receiptFile));
  const verdict = readComponentSourceVerdictV1(live, sourceRoot);
  const observation = JSON.parse(readFileSync(observationPath, "utf8"));
  const wasmSha256 = await fileSha256(wasm);
  if (receipt.pluginId !== pluginId || receipt.wasmSha256 !== wasmSha256 || verdict.kind !== "current" ||
      observation.rawWasmSha256 !== rawWasmSha256 || observation.wasmSha256 !== wasmSha256 ||
      observation.buildStartedAtMs !== buildStartedAtMs || observation.sourceDigest !== sourceDigest ||
      typeof observation.bundleSha256 !== "string" || typeof observation.supportSha256 !== "string" ||
      sha(JSON.stringify(observation)) !== receipt.provenanceSha256) {
    throw new Error(`${pluginId} is not the current build: ${JSON.stringify(verdict)}`);
  }
  if (await bundleSha256(live, receiptFile) !== observation.bundleSha256 ||
      await browserSupportSha256(vendorPath, workerPath) !== observation.supportSha256) {
    throw new Error(`${pluginId} browser files have changed since publication`);
  }
  console.log(process.argv[4] === "--with-provenance" ? `${wasmSha256} ${receipt.provenanceSha256}` : wasmSha256);
  process.exit(0);
}
const { transpilePluginComponentModulesAsync, rewritePreview2ShimImports } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🟦️.ts`).href);
const { stripWasmDebugSectionsV1 } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🟦️.ts`).href);
const { hostShimSource } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts`).href);
const { shardWorkerSource } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts`).href);
const { monolithicComponentTable, pluginComponentBridgeSource } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts`).href);
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🛂️descriptor/🟦️.ts`).href);
const { ensurePreview2ShimVendorAt } = await import(pathToFileURL(`${F}/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts`).href);
const { parseDepInfoV1 } = await import(pathToFileURL(`${R}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts`).href);
const depInfo = readFileSync(join(target, `${base}.d`), "utf8");
const observed = parseDepInfoV1(depInfo).dependencies.map((path: string) => resolve(sourceRoot, hub.workspace, path));
if (!observed.length) throw new Error(`Cargo dependency information is empty for ${pluginId}`);
if (sourceSnapshot && observed.some((path: string) =>
  path.startsWith(R + sep) && !path.startsWith(join(R, ".cache") + sep) && !path.startsWith(generated + sep),
)) {
  throw new Error(`Rebuild ${pluginId} without live workspace inputs`);
}
const paths = new Set([...observed, join(sourceRoot, ".cargo/config.toml"), join(sourceRoot, "rust-toolchain.toml"),
  join(sourceRoot, hub.workspace, "Cargo.toml"), join(sourceRoot, hub.workspace, "Cargo.lock"), join(sourceRoot, hub.workspace, hub.manifest)]);
const sourceInputs = [...paths].filter(path =>
  path.startsWith(sourceRoot + sep) && !path.startsWith(join(sourceRoot, ".cache") + sep) && !path.startsWith(generated + sep),
);
const expectedSourceHashes = sourceSnapshot ? (() => {
  const manifest = JSON.parse(readFileSync(`${sourceRoot}.manifest.json`, "utf8"));
  if (manifest.version !== 1 || manifest.open || !manifest.entries) throw new Error("Process acceptance snapshot manifest is not sealed");
  return new Map<string, string>(sourceInputs.flatMap(path => {
    const name = relative(sourceRoot, path).split(sep).join("/");
    if (name === ".cargo/config.toml") return [];
    const hash = manifest.entries[name]?.[1];
    if (!/^[a-f0-9]{64}$/u.test(hash)) throw new Error(`Missing frozen source hash for ${name}`);
    return [[name, hash] as const];
  }));
})() : undefined;
if (expectedSourceHashes) Bun.gc(true);
const sources = componentSourcesV1(sourceInputs.map(path => {
  const before = statSync(path);
  const name = relative(sourceRoot, path).split(sep).join("/");
  if (before.mtimeMs > buildStartedAtMs) throw new Error(`Rebuild ${pluginId}: ${name} changed after Cargo started`);
  const digest = sha(readFileSync(path));
  const expected = expectedSourceHashes?.get(name);
  if (expected !== undefined && digest !== expected) throw new Error(`Frozen source changed: ${name}`);
  const after = statSync(path);
  if (before.mtimeMs !== after.mtimeMs || before.size !== after.size) throw new Error(`Source changed while hashing ${name}`);
  return [name, digest] as const;
}));
const out = join(work, "transpiled");
rmSync(work, { recursive: true, force: true }); mkdirSync(work, { recursive: true });
if (rawWasmInfo.size > ITERATE_COMPONENT_MAX_BYTES) {
  writeFileSync(wasm, stripWasmDebugSectionsV1(readFileSync(rawWasm), true));
  Bun.gc(true);
} else copyFileSync(rawWasm, wasm);
const wasmInfo = statSync(wasm);
if (wasmInfo.size > ITERATE_COMPONENT_MAX_BYTES) throw new Error(`${pluginId} is over the prototype limit after stripping names`);
const wasmSha256 = await fileSha256(wasm);
ensurePreview2ShimVendorAt(vendorPath, R);
await transpilePluginComponentModulesAsync(wasm, out, base, { repoRoot: R, mode: "prototype", preview2VendorDir: vendorPath, environment: process.env });
const dest = join(root, `${hub.directoryName}.staging`); rmSync(dest, { recursive: true, force: true }); mkdirSync(dest, { recursive: true });
cpSync(out, dest, { recursive: true });
writeFileSync(join(dest, PLUGIN_HOST_SHIM_FILE), hostShimSource());
rewritePreview2ShimImports(join(dest, `${base}.js`), vendorPath);
const probe = spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(dest, `${base}.js`)], { encoding: "utf8", maxBuffer: 1 << 28, cwd: R });
if (probe.status !== 0) throw new Error(`probe ${hub.pluginId}: ${probe.stderr.slice(-2000)}`);
const d = finalizePluginDescriptor(Buffer.from(probe.stdout.trim(), "base64"), hub.pluginId);
const rustc = spawnSync("rustc", ["-vV"], { encoding: "utf8" });
if (rustc.status !== 0) throw new Error("Cannot identify the fallback Rust toolchain");
const toolchain = rustToolchainIdentityFromVersionV1(rustc.stdout);
writeFileSync(join(dest, "🛂️.descriptor.semio"), d.pack); writeFileSync(join(dest, "🔣️.json"), d.json);
writeFileSync(join(dest, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, monolithicComponentTable(JSON.parse(d.json), base)));
writeFileSync(join(dest, COMPONENT_SOURCES_FILE), encodeComponentSourcesV1(sources));
const stagedWorker = join(work, SHARD_WORKER_FILE);
writeFileSync(stagedWorker, shardWorkerSource());
const observation = { kind: "local-cargo-dep-info", toolchain, buildStartedAtMs, sourceDigest, rawWasmSha256, wasmSha256, sourceTreeDigest: sources.sourceTreeDigest, bundleSha256: await bundleSha256(dest, receiptFile), supportSha256: await browserSupportSha256(vendorPath, stagedWorker) };
const receipt = { schema: "semio.plugin.component-receipt/v1", pluginId: hub.pluginId, packageId: hub.packageId, profile: "prototype", target: "wasm32-wasip2", wasmSha256, wasmBytes: wasmInfo.size, semanticDescriptorSha256: sha(Buffer.from(probe.stdout.trim(), "base64")), toolchain, sourceTreeDigest: sources.sourceTreeDigest, provenanceSha256: sha(JSON.stringify(observation)) } as const;
writeFileSync(join(dest, receiptFile), encodeComponentReceiptV1(receipt));
const verdict = readComponentSourceVerdictV1(dest, sourceRoot);
const currentRawWasm = statSync(rawWasm);
if (verdict.kind !== "current" || statSync(buildStart).mtimeMs !== buildStartedAtMs || readFileSync(buildStart, "utf8").trim() !== sourceDigest ||
    currentRawWasm.size !== rawWasmInfo.size || currentRawWasm.mtimeMs !== rawWasmInfo.mtimeMs) {
  throw new Error(`${pluginId} changed while preparing browser publication: ${JSON.stringify(verdict)}`);
}
mkdirSync(shardPath, { recursive: true });
const incomingWorker = `${workerPath}.staging-${process.pid}`;
try {
  copyFileSync(stagedWorker, incomingWorker);
  renameSync(incomingWorker, workerPath);
} finally {
  rmSync(incomingWorker, { force: true });
}
writeFileSync(observationPath, JSON.stringify(observation));
const previous = `${live}.previous`;
if (!existsSync(live) && existsSync(previous)) renameSync(previous, live);
rmSync(previous, { recursive: true, force: true });
if (existsSync(live)) renameSync(live, previous);
try {
  renameSync(dest, live);
} catch (error) {
  if (existsSync(previous)) renameSync(previous, live);
  throw error;
}
rmSync(previous, { recursive: true, force: true });
console.log("published", hub.pluginId, live, readdirSync(live).length, "files");
