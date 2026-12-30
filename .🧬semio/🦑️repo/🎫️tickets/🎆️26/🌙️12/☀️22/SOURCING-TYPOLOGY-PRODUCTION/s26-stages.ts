/** 🏭️ Turns a release component wasm of the sourcing app into its browser module folder with the stage code of S26, without the compiler area.
 * usage: taskpolicy -c utility nice -n 5 bun s26-stages.ts --out <empty dir> [--wasm <component>] [--dep-info <file.d>]
 * --describe <emitter built from the same tree> cross-checks the module descriptor; "none" skips that check.
 * replay: add --transpiled <transpile stage dir> --reference <published module dir>, which skips native transpile and takes receipt identity and sources from the reference. */
import { createHash } from "node:crypto";
import { constants, copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { parseArgs } from "node:util";

const home = homedir(), tree = "/Users/ueli/t/s26", ticket = import.meta.dirname;
const { values: options } = parseArgs({ options: {
  wasm: { type: "string", default: `${home}/t/s26-wasm/wasm32-wasip2/release/semio_hub_sourcing_component.wasm` },
  "dep-info": { type: "string" },
  out: { type: "string" },
  transpiled: { type: "string" },
  reference: { type: "string" },
  "transpile-bin": { type: "string", default: `${home}/.l/3f08/x/p-16c1dec9/m/published/bffd48c7706ccf181162/release/semio-native-transpile` },
  "wasm-opt": { type: "string", default: "/Users/ueli/Documents/semio/.cache/b/t/m/binaryen/130/darwin-arm64-79d3ab9f417d9e215f15f598f523d001a7d9ac1e59367e5c869fbdabd1cba72e/bin/wasm-opt" },
  describe: { type: "string", default: `${home}/t/s26-wasm/release/semio-plugin-describe` },
  work: { type: "string", default: `${home}/t/s26-stages` },
} });
if (!options.out) throw Error("--out <directory> required");
const out = resolve(options.out);
if (existsSync(out) && readdirSync(out).length) throw Error(`${out} is not empty`);
if (!!options.transpiled !== !!options.reference) throw Error("--transpiled and --reference belong together");

const plugin = `${tree}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, bundle = `${plugin}/🌐️browser-bundle`, materialization = `${bundle}/🏗️materialization`;
const load = (path: string) => import(path);
const [commands, shim, bridge, modules, preview2, debug, core, wasmOpt, native, descriptor, inventory, component, sources, transpileReceipt, imports, contract, registry, stageCache, provenance, schema] = await Promise.all([
  `${materialization}/🚀️commands/🟦️.ts`, `${materialization}/🪢️host-shim-source/🟦️.ts`, `${materialization}/🌉️component-bridge-source/🟦️.ts`, `${materialization}/🟦️.ts`,
  `${materialization}/🩹️preview2-shim-patches/🟦️.ts`, `${materialization}/🪶️strip-debug/🟦️.ts`, `${materialization}/🪶️strip-debug/🧵️core/🟦️.ts`, `${materialization}/🪶️wasm-opt/🟦️.ts`,
  `${materialization}/🦀️native-transpile/🟦️.ts`, `${bundle}/🛂️descriptor/🟦️.ts`, `${bundle}/📦️distribution/📋️inventory/🟦️.ts`, `${plugin}/🖨️describe/🏷️component-receipt/🟦️.ts`,
  `${plugin}/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts`, `${materialization}/🧾️transpile-receipt/🟦️.ts`, `${bundle}/🕸️imports/🟦️.ts`, `${materialization}/🧾️contract/🟦️.ts`,
  `${plugin}/📇️registry/📦️deployment/🟦️.ts`, `${tree}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts`,
  `${tree}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts`, `${plugin}/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts`,
].map(load));

const PLUGIN = "sourcing", PACKAGE_ID = "semio:sourcing", PACKAGE = "semio-hub-sourcing-component", base = PACKAGE.replaceAll("-", "_");
const COMPOSITION = "🌎️hub/🧩️compositions/🪵️sourcing", CRATE = `${COMPOSITION}/🧩️component/📦️packages/🦀️rust`, DIRECTORY = "🪵️sourcing";
const COMPONENT_SOURCES = sources.COMPONENT_SOURCES_FILE as string, RECEIPT = component.COMPONENT_RECEIPT_FILE as string;

const sha = (value: string | Uint8Array) => createHash("sha256").update(value).digest("hex");
const file = (path: string) => inventory.fileDigest(path) as Promise<string>;
const started = Date.now();
const step = (text: string) => console.log(`[${((Date.now() - started) / 1000).toFixed(1).padStart(6)}s] ${text}`);
function run(command: string, args: readonly string[], cwd = tree): Buffer {
  const result = spawnSync(command, args, { cwd, maxBuffer: 64 << 20, stdio: ["ignore", "pipe", "inherit"] });
  if (result.status !== 0) throw Error(`${command} failed (${result.status ?? result.signal})`);
  return result.stdout;
}
const clone = (from: string, to: string) => { mkdirSync(dirname(to), { recursive: true }); copyFileSync(from, to, constants.COPYFILE_FICLONE); };

mkdirSync(options.work!, { recursive: true });
const work = mkdtempSync(join(options.work!, "run-")), module = join(work, "modules", DIRECTORY), vendor = join(work, "modules", imports.PREVIEW2_VENDOR_RELATIVE);
step(`work ${work}`);

const published = options.reference ? component.parseComponentReceiptV1(readFileSync(join(options.reference, RECEIPT), "utf8")) : null;
let rawSha256: string, rawBytes: number, strippedSha256: string, transpiled: string;
const materializationIdentity = sha((await Promise.all(["🟦️.ts", "🧬️jco-module-rewrites/🟦️.ts", "🧾️contract/🟦️.ts", "🦀️native-transpile/🟦️.ts"].map(path => file(`${materialization}/${path}`)))).join("\n"));
const nativeIdentity = await file(options["transpile-bin"]!);
if (published) {
  rawSha256 = strippedSha256 = published.wasmSha256; rawBytes = published.wasmBytes; transpiled = resolve(options.transpiled!);
  step(`replay of transpile stage ${transpiled}`);
} else {
  ({ rawSha256, rawBytes, strippedSha256 } = debug.wasmTranspileInputIdentityV1(readFileSync(options.wasm!)));
  transpiled = join(work, "transpiled");
  step(`native transpile ${rawBytes} bytes ${rawSha256}`);
  await debug.withDebugStrippedTranspileInputV1(options.wasm, work, async (input: string) => { run(options["transpile-bin"]!, native.nativeTranspileArgsV1(input, transpiled, base, native.PLUGIN_COMPONENT_IMPORT_MAPS_V1)); });
  await load(`${materialization}/🧬️jco-module-rewrites/🟦️.ts`).then(rewrites => { rewrites.rewriteJcoAsyncResultLiftingAt(join(transpiled, `${base}.js`)); rewrites.rewriteJcoComponentFactoryAt(join(transpiled, `${base}.js`)); });
}

async function observe(key: unknown, directory: string, names: readonly [string, string][]) {
  const files = [];
  for (const [path, source] of names) files.push({ path, sha256: await file(source), bytes: statSync(source).size });
  return { key, digest: stageCache.stageKeyDigestV1(key), files };
}
const transpiledFiles = [...(inventory.artifactFiles(transpiled) as Map<string, string>)].filter(([name]) => name !== "🧾️entry.json");
const transpileObservation = await observe(commands.transpileStageRequestV1(strippedSha256, materializationIdentity, base, nativeIdentity), transpiled, transpiledFiles.sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b))));

const optimized = join(work, "optimized"), optimizedRows: { core: string; observation: unknown }[] = [];
mkdirSync(optimized);
for (const name of wasmOpt.pluginCoreModuleFilesV1(transpiled, base) as string[]) {
  const source = join(transpiled, name), stage = join(optimized, name), target = join(stage, "core.wasm"), bytes = statSync(source).size, input = await file(source);
  mkdirSync(stage);
  let key;
  if (wasmOpt.pluginCoreUsesOptimizerV1(bytes)) {
    const binary = options["wasm-opt"]!, args = wasmOpt.pluginWasmOptArgsV1(bytes);
    key = commands.optimizeStageRequestV1(input, run(binary, ["--version"]).toString().trim(), args, await file(binary));
    step(`wasm-opt ${name}`);
    run(binary, [source, ...args, "-o", target]);
  } else {
    key = commands.stripMetadataStageRequestV1(input, await file(`${materialization}/🪶️strip-debug/🧵️core/🟦️.ts`));
    step(`strip metadata ${name}`);
    await core.stripCoreMetadataV1(source, target);
  }
  optimizedRows.push({ core: name, observation: await observe(key, stage, [["core.wasm", target]]) });
}

step("assemble");
for (const [name, path] of transpiledFiles) clone(wasmOpt.pluginCoreModuleFilesV1(transpiled, base).includes(name) ? join(optimized, name, "core.wasm") : path, join(module, name));
writeFileSync(join(module, contract.PLUGIN_HOST_SHIM_FILE), shim.hostShimSource());
modules.rewritePreview2ShimImports(join(module, `${base}.js`), vendor);
preview2.ensurePreview2ShimVendorAt(vendor, tree);

step("probe describe() under node JSPI");
const probe = run("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", descriptor.PLUGIN_DESCRIPTOR_PROBE_SOURCE, join(module, `${base}.js`)]);
const semantic = Buffer.from(probe.toString().trim(), "base64");
const { pack, json } = descriptor.finalizePluginDescriptor(semantic, PLUGIN);

let emitterAgrees: boolean | undefined;
if (!published && options.describe !== "none") {
  step("cross-check: native descriptor emitter");
  const staging = join(work, "describe");
  mkdirSync(staging);
  run(options.describe!, ["describe", resolve(options.wasm!), "--out", staging]);
  emitterAgrees = readFileSync(join(staging, "🛂️.descriptor.semio")).equals(semantic);
  if (!emitterAgrees) throw Error(`native emitter and module describe() disagree, see ${staging}`);
}

/** 🌳️ Source rows from the top level dep-info of a plain cargo build and the path crates of its dependency closure, with the manifest and toolchain probes the official receipt records. */
function collectSources() {
  const depInfo = options["dep-info"] ?? options.wasm!.replace(/\.wasm$/, ".d");
  const roots = { repository: tree, build: `${home}/t/s26-wasm`, cargoHome: `${home}/t/s26-cargo` };
  const digest = (path: string) => { try { return statSync(path).isFile() ? sha(readFileSync(path)) : null; } catch { return null; } };
  const manifestOf = (path: string): string | undefined => { for (let directory = dirname(path); directory.startsWith(tree); directory = dirname(directory)) if (existsSync(join(directory, "Cargo.toml"))) return join(directory, "Cargo.toml"); };
  const units = new Map<string, { message: { manifest_path: string }; inputs: { path: string; kind: "file"; sha256: string }[]; artifacts: never[] }>();
  for (const path of provenance.cargoDepInfoSourcesV1(readFileSync(depInfo, "utf8")) as string[]) {
    const manifest = manifestOf(path), sha256 = digest(path);
    if (!manifest || !sha256 || path.startsWith(roots.build)) continue;
    let unit = units.get(manifest);
    if (!unit) units.set(manifest, unit = { message: { manifest_path: manifest }, inputs: [], artifacts: [] });
    unit.inputs.push({ path, kind: "file", sha256 });
  }
  const cargo = `${home}/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin`;
  const metadata = JSON.parse(run("env", [`CARGO_HOME=${roots.cargoHome}`, `RUSTC=${cargo}/rustc`, "RUSTC_WRAPPER=", "CARGO_BUILD_RUSTC_WRAPPER=", `${cargo}/cargo`, "metadata", "--offline", "--locked", "--format-version=1", "--filter-platform", schema.COMPONENT_TARGET, "--manifest-path", join(tree, COMPOSITION, "Cargo.toml")]).toString()) as { packages: { id: string; name: string; source: string | null; manifest_path: string }[]; resolve: { nodes: { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }[] } };
  const nodes = new Map(metadata.resolve.nodes.map(node => [node.id, node])), packages = new Map(metadata.packages.map(item => [item.id, item])), closure = [metadata.packages.find(item => item.name === PACKAGE)!.id];
  for (let index = 0; index < closure.length; index++) for (const dep of nodes.get(closure[index]!)!.deps) if (dep.dep_kinds.some(row => row.kind !== "dev") && !closure.includes(dep.pkg)) closure.push(dep.pkg);
  for (const item of closure.map(id => packages.get(id)!)) if (item.source === null && !units.has(item.manifest_path)) units.set(item.manifest_path, { message: { manifest_path: item.manifest_path }, inputs: [], artifacts: [] });
  const probes = new Set<string>([join(tree, COMPOSITION, "Cargo.lock")]);
  for (const manifest of units.keys()) for (let directory = dirname(manifest); directory.startsWith(tree); directory = dirname(directory))
    for (const name of ["Cargo.toml", ".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain"]) probes.add(join(directory, name));
  const manifest = join(tree, CRATE, "Cargo.toml"), invocationInputs = [...probes].map(path => ({ path, sha256: digest(path) }));
  const observed = { manifest, cwd: tree, args: [], invocationInputs, units: [...units.values()], buildResources: [] };
  const digests = component.componentProvenanceDigestsV1(observed, roots);
  const rows = new Map<string, string | null>();
  for (const unit of units.values()) for (const input of unit.inputs) rows.set(provenance.cargoProvenanceSourceV1(input.path, roots), input.sha256);
  for (const row of provenance.cargoComponentInvocationInputsV1(observed, roots)) { const path = provenance.cargoProvenanceSourceV1(row.path, roots); if (path) rows.set(path, row.sha256); }
  const list = sources.componentSourcesV1(rows);
  if (list.sourceTreeDigest !== digests.sourceTreeDigest) throw Error("source list and receipt digest differ");
  return { list, provenanceSha256: digests.provenanceSha256 };
}

const list = published ? sources.parseComponentSourcesV1(readFileSync(join(options.reference!, COMPONENT_SOURCES), "utf8")) : null;
const collected = list ? { list, provenanceSha256: published.provenanceSha256 } : collectSources();
const receipt = {
  schema: schema.COMPONENT_RECEIPT_SCHEMA_ID, pluginId: PLUGIN, packageId: PACKAGE_ID, profile: "release", target: schema.COMPONENT_TARGET, wasmSha256: rawSha256, wasmBytes: rawBytes,
  semanticDescriptorSha256: sha(semantic),
  toolchain: published?.toolchain ?? component.rustToolchainIdentityFromVersionV1(run(`${home}/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc`, ["-vV"]).toString()),
  sourceTreeDigest: collected.list.sourceTreeDigest, provenanceSha256: collected.provenanceSha256,
};
const encodedReceipt = component.encodeComponentReceiptV1(receipt);
component.parseComponentReceiptV1(encodedReceipt);
const evidence = transpileReceipt.admitTranspileReceiptV1({ version: 1, profile: "release", componentReceiptSha256: sha(encodedReceipt), rawComponentSha256: rawSha256, strippedComponentSha256: strippedSha256, transpile: transpileObservation, optimized: optimizedRows });
const payload: [string, string | Uint8Array][] = [
  ["🛂️.descriptor.semio", pack], ["🔣️.json", json], [RECEIPT, encodedReceipt], [COMPONENT_SOURCES, sources.encodeComponentSourcesV1(collected.list)],
  ["🧾️transpile.json", JSON.stringify(evidence) + "\n"], [registry.MODULE_BRIDGE_FILE, bridge.pluginComponentBridgeSource(base, bridge.monolithicComponentTable(JSON.parse(json), base))],
];
for (const [name, value] of payload) writeFileSync(join(module, name), value);

const names = [...(inventory.artifactFiles(module) as Map<string, string>).keys()].sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
const cores = [];
for (const name of wasmOpt.pluginCoreModuleFilesV1(module, base) as string[]) cores.push({ path: name, bytes: statSync(join(module, name)).size, sha256: await file(join(module, name)) });
transpileReceipt.verifyPublishedCoresV1(evidence, cores);
for (const name of names) clone(join(module, name), join(out, name));
writeFileSync(join(out, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: registry.componentModuleOwnerV1(CRATE), files: names }) + "\n");
step(`done: ${names.length + 1} files in ${out}${emitterAgrees ? ", native emitter agrees byte for byte" : ""}`);

if (options.reference) {
  const reference = resolve(options.reference), mine = new Set([...names, ".semio-artifact.json"]);
  const theirs = new Set([...(inventory.artifactFiles(reference) as Map<string, string>).keys()]);
  if (existsSync(join(reference, ".semio-artifact.json"))) theirs.add(".semio-artifact.json");
  let same = 0;
  const differ: string[] = [];
  for (const name of new Set([...mine, ...theirs])) {
    if (!mine.has(name) || !theirs.has(name)) differ.push(`${name} only in ${mine.has(name) ? "output" : "reference"}`);
    else if (await file(join(out, name)) === await file(join(reference, name))) same++;
    else differ.push(name);
  }
  step(`compare with ${reference}: ${same} identical, ${differ.length} different${differ.length ? `\n  ${differ.join("\n  ")}` : ""}`);
}
rmSync(work, { recursive: true });
