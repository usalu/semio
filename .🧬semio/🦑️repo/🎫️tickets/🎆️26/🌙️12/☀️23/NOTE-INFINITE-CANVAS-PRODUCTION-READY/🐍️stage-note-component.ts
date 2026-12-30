import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, sep } from "node:path";
import type { IssuedScriptInvocationV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";

/** 📦️ Stages the note component linked by `🔒️wasm-note-held.sh` with the repo's own post-link functions (describe, native transpile, optimise,
 * browser module assembly, `describe()` probe, receipts, committed descriptor pair); only the orchestration of the official driver stages is
 * reimplemented, without their lease and authority machinery. The module is built in a sibling directory of its destination and swapped in by rename.
 * Usage: `repo tools exec --light bun -- <this file> [prototype|release] [--capture <capture.json>] [--emitter-capture <capture.json>]` from the workspace root.
 * @see ./📓️note-verify.md */

const root = process.cwd();
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const plugin = join(os, "🔌️plugin");
const bundle = join(plugin, "🌐️browser-bundle");
const materialization = join(bundle, "🏗️materialization");
const native = join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build");

const receipts = await import(join(plugin, "🖨️describe/🏷️component-receipt/🟦️.ts"));
const sourcesApi = await import(join(plugin, "🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts"));
const { staleDescriptorEmitterInputsV1 } = await import(join(plugin, "🖨️describe/🛠️emitter/🌡️freshness/🟦️.ts"));
const { componentStageTargetV1, settleComponentDescriptorV1 } = await import(join(plugin, "🖨️describe/🧩️component-stage/🟦️.ts"));
const { verifySemanticDescriptorPairBytesV1 } = await import(join(plugin, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const { componentModuleOwnerV1, MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
const commands = await import(join(materialization, "🚀️commands/🟦️.ts"));
const { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } = await import(join(materialization, "🟦️.ts"));
const { nativeTranspileBinaryV1, nativeTranspileRequiresBuildV1 } = await import(join(materialization, "🦀️native-transpile/🟦️.ts"));
const { wasmTranspileInputIdentityV1 } = await import(join(materialization, "🪶️strip-debug/🟦️.ts"));
const { hostShimSource } = await import(join(materialization, "🪢️host-shim-source/🟦️.ts"));
const { pluginComponentBridgeSource, monolithicComponentTable } = await import(join(materialization, "🌉️component-bridge-source/🟦️.ts"));
const { shardWorkerSource } = await import(join(materialization, "🧵️shard-worker-source/🟦️.ts"));
const { PLUGIN_HOST_SHIM_FILE, SHARD_WORKER_FILE } = await import(join(materialization, "🧾️contract/🟦️.ts"));
const { captureBrowserReceiptV1 } = await import(join(materialization, "🧾️browser-receipt/🟦️.ts"));
const { admitTranspileReceiptV1, verifyPublishedCoresV1 } = await import(join(materialization, "🧾️transpile-receipt/🟦️.ts"));
const { PREVIEW2_VENDOR_RELATIVE } = await import(join(bundle, "🕸️imports/🟦️.ts"));
const { finalizePluginDescriptor } = await import(join(bundle, "🛂️descriptor/🟦️.ts"));
const { artifactFiles, fileDigest } = await import(join(bundle, "📦️distribution/📋️inventory/🟦️.ts"));
const { stageCacheV1 } = await import(join(native, "🗃️stage-cache/🟦️.ts"));
const { decodeCargoProvenanceV1 } = await import(join(native, "🧾️receipt/🟦️.ts"));
const { invocationProvenanceLeavesV1, componentProvenanceFromClosureV1 } = await import(join(native, "🧩️component-pass/🟦️.ts"));

export const sha256 = (bytes: Uint8Array | string): string => createHash("sha256").update(bytes).digest("hex");

const { captureOwnedCommandV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts"));
const { receiveOrOpenScriptProcessInvocationV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
const { scriptCompilerAdmissionControlV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🎫️lease/🟦️.ts"));

/** 🏠️ Identifies Cargo's home from a registry manifest while preserving native path separators. */
export function cargoRegistryHome(manifest: string): string | undefined {
  const registry = /[\\/]registry[\\/]src[\\/][^\\/]+[\\/][^\\/]+[\\/]Cargo\.toml$/u.exec(manifest);
  if (!registry) return undefined;
  const home = manifest.slice(0, registry.index);
  return home === "" || /^[a-z]:$/iu.test(home) ? manifest.slice(0, registry.index + 1) : home;
}

/** 🧾️ The component provenance of one narrow cargo invocation, every observed unit of which belongs to the component's closure, derived by the release driver's own leaf and closure functions. */
export function provenanceOf(text: string, repository: string = root, profile?: "prototype" | "release") {
  const observed = decodeCargoProvenanceV1(text);
  if (profile !== undefined) requireProfile(observed.args, profile);
  const cargoHome = observed.units.map(unit => cargoRegistryHome(unit.message.manifest_path)).find(path => path !== undefined);
  if (!cargoHome) throw new Error("cargo receipt names no registry crate, so the cargo home is unknown");
  const roots = { repository, build: observed.buildDirectory, cargoHome };
  const { leaves, sources } = invocationProvenanceLeavesV1(observed, receipts.COMPONENT_TARGET, roots);
  const provenance = componentProvenanceFromClosureV1(new Set(leaves.keys()), leaves, sources, { staged: observed, target: receipts.COMPONENT_TARGET, roots });
  return { observed, provenance };
}

/** 🎚️ Refuses a cargo invocation that did not build the component with the selectors of the requested component profile: either the named profile, or for `prototype` the implicit dev profile carrying the repository's component selectors. */
export function requireProfile(args: readonly string[], profile: "prototype" | "release"): void {
  const profileFlag = args.indexOf("--profile");
  const inline = args.find(arg => arg.startsWith("--profile="))?.slice("--profile=".length);
  const selected = profileFlag >= 0 ? args[profileFlag + 1] : inline ?? (args.includes("--release") ? "release" : undefined);
  const dev = selected === undefined && ['--config=profile.dev.strip="symbols"', '--config=profile.dev.opt-level="s"', "--config=profile.dev.debug=0"].every((row) => args.includes(row) || args.some((arg, index) => arg === "--config" && `--config=${args[index + 1]}` === row));
  if (selected !== profile && !(profile === "prototype" && dev)) throw new Error(`the cargo invocation did not build the ${profile} component profile (--profile ${selected ?? "dev"}, component selectors ${dev})`);
}

/** 🧩️ Assembles, probes and publishes one browser module and its browser receipt under `modulesRoot` from transpiled files, exactly the file set the official browser stage writes. */
export async function publishModule(control: ReturnType<typeof scriptCompilerAdmissionControlV1>, input: {
  requireCurrent?: () => void;
  modulesRoot: string; target: any; profile: "prototype" | "release"; wasmSha256: string; wasmBytes: number; strippedSha256: string;
  transpiled: string; observation: any; optimized: { directory: string; cores: readonly unknown[] } | null; semanticSha256: string;
  toolchain: string; provenance: { sourceTreeDigest: string; root: string; sources: Iterable<readonly [string, string | null]> };
}) {
  const { modulesRoot, target, profile } = input, base = target.packageName.replaceAll("-", "_");
  const receipt = receipts.componentReceiptValueV1({
    schema: receipts.COMPONENT_RECEIPT_SCHEMA_ID, pluginId: target.pluginId, packageId: target.packageId, profile, target: receipts.COMPONENT_TARGET,
    wasmSha256: input.wasmSha256, wasmBytes: input.wasmBytes, semanticDescriptorSha256: input.semanticSha256, toolchain: input.toolchain,
    sourceTreeDigest: input.provenance.sourceTreeDigest, provenanceSha256: input.provenance.root,
  });
  const sources = sourcesApi.componentSourcesV1(input.provenance.sources);
  if (sources.sourceTreeDigest !== receipt.sourceTreeDigest) throw new Error("source rows do not hash to the receipt's source tree digest");
  const vendor = join(modulesRoot, PREVIEW2_VENDOR_RELATIVE);
  if (!existsSync(vendor)) throw new Error(`no preview2 shim vendor directory at ${vendor}`);
  mkdirSync(join(modulesRoot, ".r"), { recursive: true });
  const stage = mkdtempSync(join(modulesRoot, `.${target.pluginId}-next-`)), receiptStage = mkdtempSync(join(modulesRoot, ".r", `.${target.pluginId}-next-`));
  try {
    for (const [name, path] of artifactFiles(input.transpiled)) {
      const source = input.optimized && existsSync(join(input.optimized.directory, name)) ? join(input.optimized.directory, name) : path;
      mkdirSync(dirname(join(stage, name)), { recursive: true });
      cpSync(source, join(stage, name));
    }
    writeFileSync(join(stage, PLUGIN_HOST_SHIM_FILE), hostShimSource());
    rewritePreview2ShimImports(join(stage, `${base}.js`), vendor);
    const semantic = await commands.probeModuleDescriptor(join(stage, `${base}.js`), root, control);
    if (sha256(semantic) !== receipt.semanticDescriptorSha256) throw new Error("the module's describe() is not the semantic descriptor the native emitter answered");
    const descriptor = finalizePluginDescriptor(semantic, target.pluginId);
    writeFileSync(join(stage, "🛂️.descriptor.semio"), descriptor.pack);
    writeFileSync(join(stage, "🔣️.json"), descriptor.json);
    writeFileSync(join(stage, receipts.COMPONENT_RECEIPT_FILE), receipts.encodeComponentReceiptV1(receipt));
    writeFileSync(join(stage, sourcesApi.COMPONENT_SOURCES_FILE), sourcesApi.encodeComponentSourcesV1(sources));
    const transpileReceipt = admitTranspileReceiptV1({ version: 1, profile, componentReceiptSha256: sha256(receipts.encodeComponentReceiptV1(receipt)), rawComponentSha256: input.wasmSha256, strippedComponentSha256: input.strippedSha256, transpile: input.observation, optimized: input.optimized?.cores ?? [] });
    writeFileSync(join(stage, "🧾️transpile.json"), JSON.stringify(transpileReceipt) + "\n");
    writeFileSync(join(stage, MODULE_BRIDGE_FILE), pluginComponentBridgeSource(base, monolithicComponentTable(JSON.parse(descriptor.json), base)));
    const cores = [];
    for (const [name, path] of artifactFiles(stage)) if (name.startsWith(`${base}.core`) && name.endsWith(".wasm")) cores.push({ path: name, bytes: statSync(path).size, sha256: await fileDigest(path) });
    verifyPublishedCoresV1(transpileReceipt, cores);
    const files = artifactFiles(stage);
    const owner = componentModuleOwnerV1(target.cratePath);
    const browserReceipt = await captureBrowserReceiptV1(files, { owner, plugin: target.pluginId, package: target.packageName, profile, sourceTreeDigest: receipt.sourceTreeDigest, provenanceSha256: receipt.provenanceSha256, sourceCutDigest: null });
    writeFileSync(join(stage, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: [...files.keys()].sort() }) + "\n");
    writeFileSync(join(receiptStage, "receipt.json"), JSON.stringify(browserReceipt) + "\n");
    writeFileSync(join(receiptStage, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: `browser-receipt:${target.cratePath}`, files: ["receipt.json"] }) + "\n");
    input.requireCurrent?.();
    swap(stage, join(modulesRoot, target.directoryName));
    swap(receiptStage, join(modulesRoot, ".r", target.directoryName));
    return receipt;
  } finally {
    rmSync(stage, { recursive: true, force: true });
    rmSync(receiptStage, { recursive: true, force: true });
  }
}

/** 🪞️ Runs the module's own `describe()` in Node from a scratch assembly of the transpiled files beside the vendor directory. */
async function moduleDescribe(transpiled: string, base: string, modulesRoot: string, work: string, control: ReturnType<typeof scriptCompilerAdmissionControlV1>): Promise<Uint8Array> {
  const scratch = join(work, "probe"), vendor = join(modulesRoot, PREVIEW2_VENDOR_RELATIVE);
  cpSync(transpiled, scratch, { recursive: true });
  writeFileSync(join(scratch, PLUGIN_HOST_SHIM_FILE), hostShimSource());
  const entry = join(scratch, `${base}.js`), text = (rewritePreview2ShimImports(entry, vendor), readFileSync(entry, "utf8"));
  writeFileSync(entry, text.replace(/(["'])(?:\.\.\/)+(🪞️vendor\/)/gu, (_match, quote: string, rest: string) => `${quote}${relative(scratch, modulesRoot).split(sep).join("/")}/${rest}`));
  return commands.probeModuleDescriptor(entry, root, control);
}

/** 🔁️ Replaces `live` with `stage` by renames, restoring the previous directory when the second rename fails. */
function swap(stage: string, live: string): void {
  const previous = `${stage}-previous`;
  if (existsSync(live)) renameSync(live, previous);
  try { renameSync(stage, live); } catch (error) { if (existsSync(previous)) renameSync(previous, live); throw error; }
  rmSync(previous, { recursive: true, force: true });
}

/** 🔎️ Selects the published host transpiler, reusing the prototype publication when release has none. */
export function nativeTranspile(profile: "prototype" | "release"): string {
  const mode = profile === "release" && !process.env.SEMIO_NATIVE_TRANSPILE_BIN &&
    nativeTranspileRequiresBuildV1(root, profile, process.env) ? "prototype" : profile;
  return nativeTranspileBinaryV1(root, mode, process.env);
}

/** 🚚️ Runs every post-link stage for the note component of one capture. */

/** 🧾️ Reads a successful Cargo capture and checks its recorded receipt bytes. */
function capturedCargoReceipt(capturePath: string): string {
  const capture = JSON.parse(readFileSync(capturePath, "utf8"));
  if (capture.schema !== "semio.cargo.capture/v1" || capture.exit.status !== 0 || !capture.receipt) {
    throw new Error(`no successful cargo capture with a provenance receipt at ${capturePath}`);
  }
  const bytes = readFileSync(capture.receipt.path);
  if (sha256(bytes) !== capture.receipt.sha256) throw new Error("cargo provenance receipt differs from the digest the capture names");
  return bytes.toString("utf8");
}

/** 📍️ Pins the native descriptor executable to the recorded Cargo binary output. */
export async function capturedEmitter(capturePath: string, binaryName: string, releaseSignal?: AbortSignal): Promise<string> {
  const text = capturedCargoReceipt(capturePath);
  const { units, cwd } = decodeCargoProvenanceV1(text);
  const targets = units.filter((unit: any) => unit.message.target?.name === "semio-plugin-describe" && unit.message.target.kind?.includes("bin"));
  const binaries = targets.flatMap((unit: any) => unit.artifacts).filter((artifact: any) => basename(artifact.path) === binaryName);
  for (const artifact of binaries) {
    for (const path of [artifact.stagedPath, artifact.path]) {
      if (path && existsSync(path) && artifact.sha256 && await fileDigest(path, releaseSignal) === artifact.sha256) {
        if (releaseSignal) await requireCurrentEmitterSources(text, cwd, releaseSignal);
        return path;
      }
    }
  }
  throw new Error(`no verified ${binaryName} executable in ${capturePath}`);
}

/** 🌡️ Admits a Release descriptor emitter only when its captured source inputs are current. */
async function requireCurrentEmitterSources(text: string, origin: string, signal: AbortSignal): Promise<void> {
  const sources = await staleDescriptorEmitterInputsV1(text, root, signal, origin);
  if (!sources.checked) throw new Error("Descriptor emitter receipt has no source inputs for the workspace");
  if (sources.stale.length) throw new Error(`Descriptor emitter has ${sources.stale.length} stale inputs: ${sources.stale.slice(0, 5).join(", ")}`);
}

/** 🪪️ Checks the installed descriptor emitter before it can qualify a Release guest. */
export async function verifyPublishedEmitter(emitter: string, signal: AbortSignal): Promise<void> {
  const compilation = join(dirname(emitter), "compilation");
  const index = JSON.parse(readFileSync(join(compilation, "index.json"), "utf8"));
  const bytes = readFileSync(join(compilation, "receipt.json"));
  if (index.version !== 1 || index.receipt?.sha256 !== sha256(bytes)) throw new Error("Descriptor emitter compilation receipt differs from its publication");
  const text = bytes.toString("utf8"), observed = decodeCargoProvenanceV1(text);
  const digest = await fileDigest(emitter, signal);
  const linked = observed.units.some(unit => unit.message.target.name === "semio-plugin-describe" &&
    unit.message.target.kind.includes("bin") && unit.artifacts.some(artifact => artifact.sha256 === digest));
  if (observed.status !== 0 || !linked) throw new Error("Descriptor emitter executable differs from its successful Cargo publication");
  await requireCurrentEmitterSources(text, index.origin.workspace, signal);
}

async function main(invocation: IssuedScriptInvocationV1): Promise<void> {
  const control = scriptCompilerAdmissionControlV1(invocation, "note-component-stage", 0);
  const { builtPluginModulesRootIn } = await import(join(os, "🧑‍💻dev/♻️activation/🟦️.ts"));
  const args = process.argv.slice(2), flag = args.indexOf("--capture");
  const profile = args.includes("release") ? "release" as const : "prototype" as const;
  const native = process.env.SEMIO_DESCRIPTOR_SOURCE !== "module";
  if (profile === "release" && !native) throw new Error("Release staging requires the native descriptor emitter");
  const capturePath = flag === -1 ? join(import.meta.dir, "🗑️generated", "wasm", profile === "release" ? "release-capture.json" : "capture.json") : args[flag + 1]!;
  const { observed, provenance } = provenanceOf(capturedCargoReceipt(capturePath), root, profile);
  const manifest = "🌎️hub/🧩️compositions/🗒️note/🧩️component/📦️packages/🦀️rust/Cargo.toml";
  const target = componentStageTargetV1(root, join(root, manifest));
  const base = target.packageName.replaceAll("-", "_");
  const artifact = observed.units.filter((unit: any) => unit.message.target?.name === base && unit.message.target.crate_types.includes("cdylib")).flatMap((unit: any) => unit.artifacts).find((row: any) => row.path.endsWith(`${base}.wasm`));
  if (!artifact?.sha256) throw new Error(`the cargo receipt lists no linked ${base}.wasm`);
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const work = mkdtempSync(join(generated, "stage-note-"));
  try {
    const wasm = join(work, `${base}.wasm`);
    const linked = [artifact.stagedPath, artifact.path].find((path: string | undefined) => path && existsSync(path));
    if (!linked) throw new Error(`the linked component is gone (lane collected): ${artifact.path}`);
    cpSync(linked, wasm);
    const bytes = readFileSync(wasm);
    if (sha256(bytes) !== artifact.sha256) throw new Error("linked component differs from the digest in the cargo receipt");
    const maximum = receipts.COMPONENT_PROFILE_POLICIES[profile].maximumBytes;
    if (bytes.byteLength > maximum) throw new Error(`component has ${bytes.byteLength} bytes, over the ${profile} bound ${maximum}`);
    const changedSources = () => [...provenance.sources]
      .filter(([path, recorded]) => sourcesApi.liveSourceSha256V1(root, path) !== recorded)
      .map(([path]) => path);
    const requireCurrentRelease = () => {
      const drift = changedSources();
      if (!drift.length) return;
      const message = `${drift.length} captured sources differ from the live tree: ${drift.slice(0, 10).join(", ")}`;
      if (profile === "release") throw new Error(message);
      console.warn(message);
    };
    requireCurrentRelease();

    const modulesRoot = builtPluginModulesRootIn(root, profile);
    const verifyDescriptor = (jsonBytes: Uint8Array, packBytes: Uint8Array) => {
      const pair = verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
      if (pair.pluginId !== target.pluginId || pair.packageId !== target.packageId || pair.role !== target.role) {
        throw new Error(`the component describes ${pair.pluginId} (${pair.packageId}, ${pair.role})`);
      }
      return { jsonBytes, packBytes, pair };
    };
    let nativeDescriptor: ReturnType<typeof verifyDescriptor> | undefined;
    if (native) {
      console.log(`describe: ${bytes.byteLength} byte component`);
      const platformBinary = process.platform === "win32" ? "semio-plugin-describe.exe" : "semio-plugin-describe";
      const emitterFlag = args.indexOf("--emitter-capture");
      const emitterCapture = emitterFlag < 0 ? undefined : args[emitterFlag + 1];
      if (emitterFlag >= 0 && !emitterCapture) throw new Error("--emitter-capture requires a capture path");
      const emitter = emitterCapture
        ? await capturedEmitter(emitterCapture, platformBinary, profile === "release" ? control.signal : undefined)
        : process.env.SEMIO_DESCRIPTOR_EMITTER ?? join(builtPluginModulesRootIn(root, "prototype"), "../tools/descriptor-emitter", process.platform, platformBinary);
      if (profile === "release" && !emitterCapture) await verifyPublishedEmitter(emitter, control.signal);
      const described = join(work, "described");
      mkdirSync(described);
      await captureOwnedCommandV1(emitter, ["describe", wasm, "--out", described], root, { env: process.env, control });
      nativeDescriptor = verifyDescriptor(readFileSync(join(described, "🔣️.json")), readFileSync(join(described, "🛂️.descriptor.semio")));
    }

    console.log("transpile");
    const environment = { ...process.env, SEMIO_NATIVE_TRANSPILE_BIN: nativeTranspile(profile) };
    const identity = wasmTranspileInputIdentityV1(bytes);
    const materializer = await Promise.all(["🟦️.ts", "🧬️jco-module-rewrites/🟦️.ts", "🧾️contract/🟦️.ts", "🦀️native-transpile/🟦️.ts"].map((name) => fileDigest(join(materialization, name))));
    const key = commands.transpileStageRequestV1(identity.strippedSha256, sha256(materializer.join("\n")), base, await fileDigest(environment.SEMIO_NATIVE_TRANSPILE_BIN));
    const cache = stageCacheV1(join(work, "cache")), transpiled = join(work, "transpiled");
    const result = await cache.run(key, transpiled, (directory: string) => transpilePluginComponentModulesAsync(wasm, directory, base, { repoRoot: root, mode: profile, preview2VendorDir: join(modulesRoot, PREVIEW2_VENDOR_RELATIVE), environment, control }), control.signal);
    const observation = await commands.verifiedStageV1(key, result, transpiled, control.signal);
    const deliverable = { profile, directory: work, wasm, receipt: join(work, receipts.COMPONENT_RECEIPT_FILE) };
    console.log("optimise");
    const optimized = await commands.optimizeComponentCoresV1({ invocation, repoRoot: root, target, deliverable, cache, work, control, environment }, { directory: transpiled, rawSha256: identity.rawSha256, rawBytes: identity.rawBytes, strippedSha256: identity.strippedSha256, observation });

    let checked = nativeDescriptor;
    if (checked === undefined) {
      const own = finalizePluginDescriptor(await moduleDescribe(transpiled, base, modulesRoot, work, control), target.pluginId);
      console.log("descriptor source: the module's own describe()");
      checked = verifyDescriptor(Buffer.from(own.json), own.pack);
    }
    const { jsonBytes, packBytes, pair } = checked;
    console.log("publish browser module");
    const receipt = await publishModule(control, { requireCurrent: profile === "release" ? requireCurrentRelease : undefined, modulesRoot, target, profile, wasmSha256: identity.rawSha256, wasmBytes: identity.rawBytes, strippedSha256: identity.strippedSha256, transpiled, observation, optimized, semanticSha256: pair.semanticSha256, toolchain: receipts.rustToolchainIdentityV1(root), provenance });
    const changed = settleComponentDescriptorV1(root, target, deliverable, { jsonBytes, packBytes }, "write");
    console.log(changed.length ? `committed descriptor pair rewritten (${changed.length} differences): ${changed.slice(0, 8).join("; ")}` : "committed descriptor pair unchanged");
    const worker = join(modulesRoot, MODULE_SHARD_DIRECTORY, SHARD_WORKER_FILE);
    if (!existsSync(worker) || readFileSync(worker, "utf8") !== shardWorkerSource()) { writeFileSync(worker, shardWorkerSource()); console.log(`shard worker refreshed from the live source: ${worker}`); }
    console.log(`receipt ${JSON.stringify(receipt)}`);
    console.log(`sources ${JSON.stringify(sourcesApi.readComponentSourceVerdictV1(join(modulesRoot, target.directoryName), root)).slice(0, 600)} at ${join(modulesRoot, target.directoryName)}`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

if (import.meta.main) await receiveOrOpenScriptProcessInvocationV1(process.env, "ticket:note-component-stage", main);
