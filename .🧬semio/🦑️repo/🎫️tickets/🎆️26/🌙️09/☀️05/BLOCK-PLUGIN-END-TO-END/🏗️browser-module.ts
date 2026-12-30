/** 🏗️ Turns a natively built Block component of the frozen copy into the browser module the site build reads: the same functions the
 * managed publisher calls (`🌐️browser-bundle/🏗️materialization/🚀️commands`), without its build leases and caches.
 *
 * Run (at most 1.5 GB through `repo capacity run`):
 *   bun 🏗️browser-module.ts --wasm <component.wasm> --descriptor <dir with 🔣️.json and 🛂️.descriptor.semio>
 *     (--messages <cargo json messages> --unit-graph <cargo unit graph> --built-at <ms> --target-dir <CARGO_TARGET_DIR> | --model <dir with 🧾️receipt.json and 🧾️sources.json>)
 *     [--frozen <F>] [--out <plugin modules root>] [--work <scratch>]
 * `SEMIO_NATIVE_TRANSPILE_BIN`, `SEMIO_WASM_OPT_BIN` and `SEMIO_WASM_OPT=0` mean what they mean to the publisher.
 */
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { spawn } from "node:child_process";
import { pathToFileURL } from "node:url";

const option = (name: string, fallback?: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  const value = at < 0 ? fallback : process.argv[at + 1];
  if (value === undefined) throw Error(`--${name} is required`);
  return value;
};
const F = resolve(option("frozen", "/private/tmp/claude-501/s/068211072079/scratchpad/f"));
const load = (path: string): Promise<any> => import(pathToFileURL(join(F, path)).href);
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const materialization = `${plugin}/🌐️browser-bundle/🏗️materialization`;
const process_ = "🧰️framework/🔨️modules/🏃️process";

const [transpiler, native, strip, wasmOpt, bounds, transpileReceipts, stages, inventory, hostShim, bridge, descriptors, vendorPatches, shardSource, contract, imports, activation, deployment, browserReceipts, receipts, sourceLists, publication, pairs, commands] = await Promise.all([
  load(`${materialization}/🟦️.ts`), load(`${materialization}/🦀️native-transpile/🟦️.ts`), load(`${materialization}/🪶️strip-debug/🟦️.ts`),
  load(`${materialization}/🪶️wasm-opt/🟦️.ts`), load(`${materialization}/📏️core-bounds/🟦️.ts`), load(`${materialization}/🧾️transpile-receipt/🟦️.ts`), load(`${process_}/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts`),
  load(`${plugin}/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts`), load(`${materialization}/🪢️host-shim-source/🟦️.ts`), load(`${materialization}/🌉️component-bridge-source/🟦️.ts`), load(`${plugin}/🌐️browser-bundle/🛂️descriptor/🟦️.ts`),
  load(`${materialization}/🩹️preview2-shim-patches/🟦️.ts`), load(`${materialization}/🧵️shard-worker-source/🟦️.ts`), load(`${materialization}/🧾️contract/🟦️.ts`), load(`${plugin}/🌐️browser-bundle/🕸️imports/🟦️.ts`),
  load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/♻️activation/🟦️.ts"), load(`${plugin}/📇️registry/📦️deployment/🟦️.ts`), load(`${materialization}/🧾️browser-receipt/🟦️.ts`),
  load(`${plugin}/🖨️describe/🏷️component-receipt/🟦️.ts`), load(`${plugin}/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts`), load(`${process_}/📦️artifacts/📤️publication/🟦️.ts`),
  load(`${plugin}/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts`), load(`${materialization}/🚀️commands/🟦️.ts`),
]);

const cratePath = "🌎️hub/🧩️compositions/🧱️block/🧩️component/📦️packages/🦀️rust";
const identity = { pluginId: "block", packageName: "semio-hub-block-component", packageId: "semio:block", directory: "🧱️block" };
const base = identity.packageName.replaceAll("-", "_");
const wasm = resolve(option("wasm"));
const descriptorDirectory = resolve(option("descriptor"));
const work = resolve(option("work", join(dirname(wasm), "browser-module-work")));
const modules = resolve(option("out", activation.builtPluginModulesRootIn(F, "release")));
const leases = join(F, ".cache/b/l/m/data");
const signal = new AbortController().signal;
const environment: Record<string, string | undefined> = { ...process.env, SEMIO_BUILD_MODE: "release" };
Object.assign(process.env, { SEMIO_BUILD_MODE: "release" });
const context = { repoRoot: F, mode: "release" as const, preview2VendorDir: join(modules, imports.PREVIEW2_VENDOR_RELATIVE), environment };
const shipOptimized = process.env.SEMIO_WASM_OPT !== "0";
const sha256 = (bytes: Uint8Array | string): string => createHash("sha256").update(bytes).digest("hex");
const started = Date.now();
const say = (text: string): void => console.log(`[browser-module ${Math.round((Date.now() - started) / 1000)}s] ${text}`);

rmSync(work, { recursive: true, force: true });
mkdirSync(work, { recursive: true });
mkdirSync(leases, { recursive: true });

async function stage(path: string, owner: string, files: ReadonlyMap<string, string>): Promise<void> {
  await publication.stageArtifacts(path, owner, files, { leaseDirectory: leases, signal });
}

/** 🧾️ The observation of one produced directory, verified the way the publisher verifies its stage cache answer. */
async function observed(key: any, directory: string): Promise<any> {
  const files = [];
  for (const [path, file] of inventory.artifactFiles(directory)) files.push({ path, bytes: lstatSync(file).size, sha256: await inventory.fileDigest(file, signal) });
  return commands.verifiedStageV1(key, { digest: stages.stageKeyDigestV1(key), files }, directory, signal);
}

// ---- component receipt and sources ----------------------------------------------------------------------------------------------
const componentBytes = readFileSync(wasm);
const pair = pairs.verifySemanticDescriptorPairBytesV1(readFileSync(join(descriptorDirectory, "🔣️.json")), readFileSync(join(descriptorDirectory, "🛂️.descriptor.semio")));
if (pair.pluginId !== identity.pluginId || pair.packageId !== identity.packageId) throw Error(`descriptor names ${pair.pluginId} (${pair.packageId})`);

async function nativeEvidence(): Promise<{ receipt: any; sources: any }> {
  const nativeBuild = await load(`${process_}/📦️artifacts/🏗️native-build/🟦️.ts`);
  const pass = await load(`${process_}/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`);
  const target = resolve(option("target-dir"));
  const cargoHome = resolve(process.env.CARGO_HOME ?? join(homedir(), ".cargo"));
  const manifest = join(F, "🌎️hub/Cargo.toml");
  const units: any[] = [], buildScripts: any[] = [];
  for (const line of readFileSync(resolve(option("messages")), "utf8").split("\n")) {
    if (!line.startsWith("{")) continue;
    const message = JSON.parse(line);
    if (message.reason === "compiler-artifact") units.push({ message, evidence: { version: 1, kind: "discovery", paths: [], producer: null } });
    else if (message.reason === "build-script-executed") buildScripts.push(message);
  }
  if (!units.length) throw Error("the messages file names no compiled unit");
  const args = ["build", "--manifest-path", "🌎️hub/Cargo.toml", "-p", identity.packageName, "--lib", "--target", "wasm32-wasip2", "--profile", "release", "--message-format=json"];
  const current = await load("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts");
  const custody = new current.CurrentPhysicalFilesV1();
  const physical = () => new current.CurrentPhysicalOwnerV1(F, nativeBuild.cargoProvenancePhysicalControlV1({ cancelled: () => false, onProgress: () => {} }), custody);
  const path = join(work, "cargo-unit-provenance-release-native.json");
  const staged = await nativeBuild.writeCompletedCargoInvocationProvenanceV1(path, { manifest, cwd: F, command: "cargo", args, buildDirectory: target, builtAtMs: Number(option("built-at")), status: 0, cancelled: false, units, buildScripts }, new Map(), cargoHome, physical);
  const roots = { repository: F, build: target, cargoHome };
  const graph = JSON.parse(readFileSync(resolve(option("unit-graph")), "utf8"));
  const closure = pass.unitGraphClosuresV1(graph, { id: "block", manifest, target: "wasm32-wasip2", profile: "release", packages: [{ name: identity.packageName, manifest: join(F, cratePath, "Cargo.toml") }] }).get(identity.packageName);
  if (!closure?.size) throw Error("the unit graph has no root for the Block component");
  const { leaves, sources } = pass.invocationProvenanceLeavesV1(staged, "wasm32-wasip2", roots);
  const provenance = pass.componentProvenanceFromClosureV1(closure, leaves, sources, { staged, target: "wasm32-wasip2", roots });
  const missing = [...closure].filter(identity_ => !leaves.has(identity_));
  say(`provenance: ${provenance.units} of ${closure.size} closure units observed, ${provenance.sources.length} sources${missing.length ? `, first unobserved ${missing[0]}` : ""}`);
  const unobservedCompilations = missing.filter(identity_ => JSON.parse(identity_)[1] !== "run-custom-build");
  if (unobservedCompilations.length) throw Error(`${unobservedCompilations.length} compiled units of the component closure were not observed: ${unobservedCompilations.slice(0, 3).join(" ")}`);
  say(`${missing.length} build-script runs carry no leaf (they declare no build resources; the publisher's componentProvenanceFromClosureV1 selects only units with a leaf)`);
  const wasmAnnounced = units.some(unit => (unit.message.filenames ?? []).some((file: string) => file.endsWith(`${base}.wasm`) && existsSync(file) && sha256(readFileSync(file)) === sha256(componentBytes)));
  if (!wasmAnnounced) throw Error("the component is not the file this cargo invocation announced");
  const receipt = receipts.componentReceiptValueV1({
    schema: receipts.COMPONENT_RECEIPT_SCHEMA_ID, pluginId: identity.pluginId, packageId: identity.packageId, profile: "release", target: receipts.COMPONENT_TARGET,
    wasmSha256: sha256(componentBytes), wasmBytes: componentBytes.byteLength, semanticDescriptorSha256: pair.semanticSha256, toolchain: receipts.rustToolchainIdentityV1(F),
    sourceTreeDigest: provenance.sourceTreeDigest, provenanceSha256: provenance.root,
  });
  return { receipt, sources: sourceLists.componentSourcesV1(provenance.sources) };
}

function modelEvidence(directory: string): { receipt: any; sources: any } {
  return { receipt: receipts.parseComponentReceiptV1(readFileSync(join(directory, "🧾️receipt.json"), "utf8")), sources: sourceLists.parseComponentSourcesV1(readFileSync(join(directory, "🧾️sources.json"), "utf8")) };
}

const { receipt, sources } = process.argv.includes("--model") ? modelEvidence(resolve(option("model"))) : await nativeEvidence();
if (receipt.wasmSha256 !== sha256(componentBytes) || receipt.wasmBytes !== componentBytes.byteLength) throw Error("the component receipt does not name these component bytes");
if (receipt.semanticDescriptorSha256 !== pair.semanticSha256) throw Error("the component receipt does not name this descriptor");
if (sources.sourceTreeDigest !== receipt.sourceTreeDigest) throw Error("the sources are not the sources the receipt names");
writeFileSync(join(work, "🧾️receipt.json"), receipts.encodeComponentReceiptV1(receipt));
writeFileSync(join(work, "🧾️sources.json"), sourceLists.encodeComponentSourcesV1(sources));
say(`component receipt: ${componentBytes.byteLength} bytes ${receipt.wasmSha256.slice(0, 12)}, ${receipt.toolchain}`);

// ---- browser support shared by every module ---------------------------------------------------------------------------------------
const support = join(work, "support");
vendorPatches.ensurePreview2ShimVendorAt(join(support, "vendor"), F);
mkdirSync(join(support, "shard"), { recursive: true });
writeFileSync(join(support, "shard", contract.SHARD_WORKER_FILE), shardSource.shardWorkerSource());
await stage(join(modules, imports.PREVIEW2_VENDOR_RELATIVE), "browser-support:preview2", inventory.artifactFiles(join(support, "vendor")));
await stage(join(modules, deployment.MODULE_SHARD_DIRECTORY), "browser-support:shard", inventory.artifactFiles(join(support, "shard")));
say("support: preview2 vendor shims and shard worker");

// ---- transpile --------------------------------------------------------------------------------------------------------------------
const nativeBinary = native.nativeTranspileBinaryV1(F, "release", environment);
const transpileBytes: Uint8Array = strip.stripWasmDebugSectionsV1(componentBytes, true);
const transpileInput = join(work, `${base}.nameless.wasm`);
writeFileSync(transpileInput, transpileBytes);
say(`name sections removed before transpilation (wasm-opt --strip-debug drops them in any case): ${componentBytes.byteLength} to ${transpileBytes.byteLength} bytes`);
const cores = bounds.componentCoreExtentsV1(transpileBytes);
say(`transpiled cores: ${cores.map((core: any) => `${core.bytes} bytes`).join(", ")}`);
bounds.requireComponentCoreBoundsV1(cores, shipOptimized ? wasmOpt.MAXIMUM_OPTIMIZED_CORE_BYTES_V1 : null);
const inputIdentity = { rawSha256: sha256(componentBytes), strippedSha256: sha256(transpileBytes) };
const materializationSources = [`${materialization}/🟦️.ts`, `${materialization}/🧬️jco-module-rewrites/🟦️.ts`, `${materialization}/🧾️contract/🟦️.ts`, `${materialization}/🦀️native-transpile/🟦️.ts`];
const materializationIdentity = sha256((await Promise.all(materializationSources.map(path => inventory.fileDigest(join(F, path))))).join("\n"));
const transpiled = join(work, "transpiled");
mkdirSync(transpiled, { recursive: true });
await transpiler.transpilePluginComponentModulesAsync(transpileInput, transpiled, base, context);
const transpileObservation = await observed(commands.transpileStageRequestV1(inputIdentity.strippedSha256, materializationIdentity, base, await inventory.fileDigest(nativeBinary)), transpiled);
say(`transpiled: ${transpileObservation.files.length} files`);

// ---- optimize ---------------------------------------------------------------------------------------------------------------------
const optimizedRows: any[] = [];
const optimized = join(work, "optimized");
if (shipOptimized) {
  mkdirSync(optimized, { recursive: true });
  for (const file of wasmOpt.pluginCoreModuleFilesV1(transpiled, base)) {
    const core = join(transpiled, file), stageDirectory = join(work, `optimize-${file}`), input = await inventory.fileDigest(core);
    const tool = wasmOpt.pluginWasmOptToolV1({ repoRoot: F }, wasmOpt.pluginCoreExtentV1(core), base);
    const version = await new Promise<string>((accept, reject) => {
      const child = spawn(tool.command, ["--version"], { stdio: ["ignore", "pipe", "inherit"] });
      let text = "";
      child.stdout.on("data", chunk => (text += chunk));
      child.on("error", reject).on("close", status => (status === 0 ? accept(text.trim()) : reject(Error("wasm-opt --version failed"))));
    });
    mkdirSync(stageDirectory, { recursive: true });
    await wasmOpt.optimizePluginCoreModuleAsync(core, join(stageDirectory, "core.wasm"), { repoRoot: F, preview2VendorDir: "", environment });
    optimizedRows.push({ core: file, observation: await observed(commands.optimizeStageRequestV1(input, version, tool.args, await inventory.fileDigest(tool.command)), stageDirectory) });
    renameSync(join(stageDirectory, "core.wasm"), join(optimized, file));
    rmSync(stageDirectory, { recursive: true, force: true });
    say(`optimized ${file}: ${lstatSync(core).size} to ${lstatSync(join(optimized, file)).size} bytes`);
  }
}
const transpileReceipt = transpileReceipts.admitTranspileReceiptV1({ version: 1, profile: "release", optimization: shipOptimized ? "applied" : "omitted", componentReceiptSha256: sha256(receipts.encodeComponentReceiptV1(receipt)), rawComponentSha256: inputIdentity.rawSha256, strippedComponentSha256: inputIdentity.strippedSha256, transpile: transpileObservation, optimized: optimizedRows });

// ---- assemble, probe, publish ----------------------------------------------------------------------------------------------------
const assembled = join(modules, `.assembling-${identity.pluginId}`);
rmSync(assembled, { recursive: true, force: true });
for (const [name, path] of inventory.artifactFiles(transpiled)) {
  const source = existsSync(join(optimized, name)) ? join(optimized, name) : path;
  mkdirSync(dirname(join(assembled, name)), { recursive: true });
  copyFileSync(source, join(assembled, name));
}
writeFileSync(join(assembled, contract.PLUGIN_HOST_SHIM_FILE), hostShim.hostShimSource());
transpiler.rewritePreview2ShimImports(join(assembled, `${base}.js`), join(modules, imports.PREVIEW2_VENDOR_RELATIVE));
const semantic = await new Promise<Buffer>((accept, reject) => {
  const child = spawn("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", descriptors.PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(assembled, `${base}.js`)], { cwd: F, stdio: ["ignore", "pipe", "pipe"], timeout: 600_000 });
  let out = "", err = "";
  child.stdout.on("data", chunk => (out += chunk));
  child.stderr.on("data", chunk => (err = (err + chunk).slice(-4000)));
  child.on("error", reject).on("close", status => (status === 0 ? accept(Buffer.from(out.trim(), "base64")) : reject(Error(`module describe() probe failed (${status}): ${err}`))));
});
if (sha256(semantic) !== receipt.semanticDescriptorSha256) throw Error(`the module's describe() (${sha256(semantic)}) is not the descriptor the receipt names (${receipt.semanticDescriptorSha256})`);
say(`probe: the module instantiates and describes ${semantic.length} bytes`);
const descriptor = descriptors.finalizePluginDescriptor(semantic, identity.pluginId);
const parsed = JSON.parse(descriptor.json);
const payload: [string, string | Uint8Array][] = [
  ["🛂️.descriptor.semio", descriptor.pack], ["🔣️.json", descriptor.json], [receipts.COMPONENT_RECEIPT_FILE, receipts.encodeComponentReceiptV1(receipt)],
  [sourceLists.COMPONENT_SOURCES_FILE, sourceLists.encodeComponentSourcesV1(sources)], ["🧾️transpile.json", `${JSON.stringify(transpileReceipt)}\n`],
  [deployment.MODULE_BRIDGE_FILE, bridge.pluginComponentBridgeSource(base, bridge.monolithicComponentTable(parsed, base))],
];
for (const [name, value] of payload) writeFileSync(join(assembled, name), value);
const files = inventory.artifactFiles(assembled);
const published: any[] = [];
for (const [name, path] of files) if (name.startsWith(`${base}.core`) && name.endsWith(".wasm")) published.push({ path: name, bytes: lstatSync(path).size, sha256: await inventory.fileDigest(path) });
transpileReceipts.verifyPublishedCoresV1(transpileReceipt, published);
const owner = deployment.componentModuleOwnerV1(cratePath);
const browserIdentity = { owner, plugin: identity.pluginId, package: identity.packageName, profile: "release" as const, sourceTreeDigest: receipt.sourceTreeDigest, provenanceSha256: receipt.provenanceSha256, sourceCutDigest: null };
const browserReceipt = await browserReceipts.captureBrowserReceiptV1(files, browserIdentity);
const output = join(modules, identity.directory);
await stage(output, owner, files);
if (!(await browserReceipts.verifyBrowserReceiptV1(inventory.artifactFiles(output), browserReceipt, browserIdentity))) {
  const kept = new Map([...inventory.artifactFiles(output)].filter(([name]) => name !== ".semio-artifact.json"));
  if (!(await browserReceipts.verifyBrowserReceiptV1(kept, browserReceipt, browserIdentity))) throw Error("the published module differs from its receipt");
}
const receiptFile = join(work, "browser-receipt.json");
writeFileSync(receiptFile, `${JSON.stringify(browserReceipt)}\n`);
await stage(join(modules, ".r", identity.directory), `browser-receipt:${cratePath}`, new Map([["receipt.json", receiptFile]]));
rmSync(assembled, { recursive: true, force: true });
say(`published ${files.size} files to ${output}`);
