/** 📦️ Packages a direct Cargo component into a verified development browser module. */
import { createHash } from "node:crypto";
import { createReadStream, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { spawnSync } from "node:child_process";
import { createInterface } from "node:readline";
import { blake3 } from "@noble/hashes/blake3.js";
import { localCargoArtifactChecksums, type LocalCargoArtifact } from "./local-cargo-artifact-checksums";
import { rewritePreview2ShimImports, transpilePluginComponentModulesAsync } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🟦️.ts";
import { hostShimSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import { monolithicComponentTable, pluginComponentBridgeSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import { PLUGIN_DESCRIPTOR_PROBE_SOURCE, finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
import { COMPONENT_RECEIPT_SCHEMA_ID, encodeComponentReceiptV1, rustToolchainIdentityFromVersionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";
import { componentSourcesV1, encodeComponentSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE, rewritePreview2ShimImportSource } from "@semio-tech/framework-plugin/browser-bundle/imports";
import { parseLocalizedLabelV1 } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🏷️localized-labels/🟦️.ts";

import { components } from "./native-component-stage-rules";
import { openSealedCompilerSource, type NativeCompilerSeal } from "./native-compiler-source";

const workspace = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
const kind = process.argv[4] ?? "requester";
if (kind !== "requester" && kind !== "brep" && kind !== "math" && kind !== "flow") throw Error(`Unknown component kind: ${kind}`);
const { base, pluginId, workspaceManifest, required } = components[kind];
const packageId = `semio:${pluginId}`;
const logFile = resolve(process.argv[2] ?? join(generated, `${kind}-native-build.log`));
const startedAt = statSync(logFile).birthtimeMs;
const mode = "prototype" as const;
const output = resolve(process.argv[3] ?? join(generated, `native-${kind}-module`));
const allowIncomplete = process.argv.includes("--allow-incomplete-source-sha");
const manifestPaths = new Set<string>();
const units: LocalCargoArtifact[] = [];
let run: { cargo: string; rustc: string; lane: string; sourceRoot?: string; sourceSeal?: NativeCompilerSeal } | undefined;
let wasm: string | undefined;
let built = false;
let componentManifest: string | undefined;
for await (const line of createInterface({ input: createReadStream(logFile), crlfDelay: Infinity })) {
  if (!line.startsWith("{")) continue;
  const row = JSON.parse(line);
  if (!run && row.lane) {
    run = row;
    wasm = join(row.lane, "wasm32-wasip2", mode, `${base}.wasm`);
  }
  if (row.manifest_path) manifestPaths.add(row.manifest_path);
  if (row.reason === "compiler-artifact") {
    units.push(row);
    if (row.filenames?.includes(wasm)) componentManifest = row.manifest_path;
  }
  if (row.reason === "build-finished") built = row.success;
}
if (!run || !wasm || !built || !componentManifest) throw Error(`A successful Cargo build must name ${base}`);
const { lane } = run;
const sourceRoot = resolve(run.sourceRoot ?? workspace);
const sealed = sourceRoot !== workspace || run.sourceSeal ? openSealedCompilerSource(sourceRoot) : undefined;
if (sealed && (!run.sourceSeal || run.sourceSeal.version !== sealed.seal.version || run.sourceSeal.sourceRoot !== sealed.root
    || run.sourceSeal.manifestSha256 !== sealed.seal.manifestSha256 || run.sourceSeal.files !== sealed.seal.files || run.sourceSeal.readOnly !== true)) {
  throw Error("Build log does not identify the active sealed compiler input");
}
if (process.env.SEMIO_NATIVE_SOURCE_ROOT && (!sealed || resolve(process.env.SEMIO_NATIVE_SOURCE_ROOT) !== sealed.root)) {
  throw Error("Build log does not belong to the requested native compiler source root");
}

const hashes = new Map<string, string>();
const observed = new Map<string, Map<string, Set<string>>>();
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
function repositoryPath(file: string) {
  const absolute = resolve(sourceRoot, file);
  const path = relative(sourceRoot, absolute).split(sep).join("/");
  const outside = (name: string) => !name || name === ".." || name.startsWith("../") || isAbsolute(name) || name.startsWith(".cache/");
  if (absolute.startsWith(lane + sep)) return;
  if (sealed && !outside(relative(workspace, absolute).split(sep).join("/"))) throw Error(`Sealed Cargo build used the live worktree: ${absolute}`);
  if (outside(path)) return;
  return path;
}
const readMtimeBoundFile = (file: string) => {
  const before = statSync(file);
  const bytes = readFileSync(file);
  const after = statSync(file);
  if (before.ino !== after.ino || after.mtimeMs !== before.mtimeMs || after.mtimeMs > startedAt) throw Error(`A manifest changed during the direct build: ${file}`);
  return bytes;
};
const componentPath = repositoryPath(componentManifest);
if (!componentPath) throw Error(`Component manifest is outside its recorded source root: ${componentManifest}`);
const packageBytes = sealed?.read(componentPath).bytes ?? readMtimeBoundFile(resolve(sourceRoot, componentManifest));
const componentPackage = Bun.TOML.parse(packageBytes.toString("utf8")) as { package?: { metadata?: { component?: { package: string } } } };
if (componentPackage.package?.metadata?.component?.package !== packageId) throw Error(`The component manifest must identify ${packageId}`);
type ManifestWitness = { path: string; sha256: string; mtimeMs: number; capturedAtMs: number; archivedSeal?: string; captureLogSha256?: string };
const manifestIndex = join(generated, "native-manifest-digests.json");
const missing = new Set<string>();
const manifestWitnesses: ManifestWitness[] = existsSync(manifestIndex) ? JSON.parse(readFileSync(manifestIndex, "utf8")) : [];
const historicalManifests = new Set<string>();
const historicalManifestWitnesses: ManifestWitness[] = [];
const sealedAuthority = sealed ? ["package.json", "📋️project.json"] : [];
for (const manifest of [...manifestPaths, workspaceManifest, join(dirname(workspaceManifest), "Cargo.lock"), ".cargo/config.toml", "rust-toolchain.toml", ...sealedAuthority]) {
  const path = repositoryPath(manifest);
  if (!path) continue;
  if (sealed) {
    hashes.set(path, sealed.read(path).sha256);
    continue;
  }
  const file = resolve(sourceRoot, manifest);
  const changedAt = statSync(file).mtimeMs;
  if (changedAt <= startedAt) {
    hashes.set(path, sha(readMtimeBoundFile(file)));
    continue;
  }
  const matching = manifestWitnesses.filter(row => row.path === path && row.mtimeMs <= startedAt && row.capturedAtMs >= startedAt && row.capturedAtMs < changedAt);
  const exact = new Set(matching.map(row => row.sha256));
  if (exact.size !== 1) {
    if (!allowIncomplete) throw Error(`A manifest changed during the direct build without an exact witness: ${file}`);
    missing.add(path);
    continue;
  }
  hashes.set(path, [...exact][0]!);
  historicalManifests.add(path);
  historicalManifestWitnesses.push(...matching);
}
for (const unit of units) {
  if (!repositoryPath(unit.target.src_path)) continue;
  for (const { path: absolute, blake3: digest } of await localCargoArtifactChecksums(unit, sourceRoot, lane, mode)) {
    const path = repositoryPath(absolute);
    if (!path) continue;
    const versions = observed.get(path) ?? new Map<string, Set<string>>();
    observed.set(path, versions);
    const owners = versions.get(digest) ?? new Set<string>();
    versions.set(digest, owners);
    owners.add(relative(lane, unit.filenames[0]!));
  }
}
type DigestWitness = { path: string; blake3: string; sha256: string };
const index = join(generated, "native-source-digests.json");
const captured = new Map((existsSync(index) ? JSON.parse(readFileSync(index, "utf8")) as DigestWitness[] : []).map(row => [`${row.path}\u0000${row.blake3}`, row.sha256]));
const historical = new Set<string>();
const conflicts = new Set<string>();
const compiledInputs: { path: string; blake3: string; sha256: string | null; units?: string[] }[] = [];
for (const [path, versions] of observed) {
  const file = join(sourceRoot, path);
  const input = sealed?.read(path);
  const bytes = input?.bytes ?? (existsSync(file) ? readFileSync(file) : undefined);
  const live = bytes ? Buffer.from(blake3(bytes)).toString("hex") : undefined;
  if (versions.size > 1) conflicts.add(path);
  for (const [digest, owners] of versions) {
    let inputSha: string | undefined;
    if (bytes && live === digest) {
      inputSha = input?.sha256 ?? sha(bytes);
    } else {
      if (sealed) throw Error(`Compiler checksum does not match sealed source ${path} (${digest})`);
      historical.add(path);
      inputSha = captured.get(`${path}\u0000${digest}`);
    }
    if (inputSha && !/^[0-9a-f]{64}$/u.test(inputSha)) inputSha = undefined;
    if (inputSha && versions.size === 1) hashes.set(path, inputSha);
    if (!inputSha) missing.add(path);
    compiledInputs.push({ path, blake3: digest, sha256: inputSha ?? null, ...(versions.size > 1 ? { units: [...owners].sort() } : {}) });
  }
}
const markerIndex = join(generated, "native-verified-source-markers.json");
const markerWitnesses: (DigestWitness & { marker: string })[] = existsSync(markerIndex) ? JSON.parse(readFileSync(markerIndex, "utf8")) : [];
for (const [suffix, contents] of required) {
  const paths = [...observed.keys()].filter(file => file.endsWith(suffix));
  const [path] = paths;
  if (!path || paths.length !== 1) throw Error(`Build provenance lacks a unique expected source at ${suffix}`);
  const absolute = join(sourceRoot, path);
  const live = sealed?.read(path).bytes ?? (existsSync(absolute) ? readFileSync(absolute) : undefined);
  const liveDigest = live ? Buffer.from(blake3(live)).toString("hex") : undefined;
  for (const input of compiledInputs.filter(row => row.path === path)) {
    const verified = live && liveDigest === input.blake3
      ? contents.test(live.toString("utf8"))
      : Boolean(input.sha256 && markerWitnesses.some(row => row.path === path && row.sha256 === input.sha256 && row.blake3 === input.blake3 && row.marker === contents.source));
    if (!verified) throw Error(`Build provenance lacks the expected compiled source at ${suffix} (${input.blake3})`);
  }
}
const partial = missing.size > 0 || conflicts.size > 0;
if (partial && !allowIncomplete) throw Error(`Source provenance is incomplete. Missing SHA-256 witnesses: ${[...missing].join(", ")}. Conflicting compiled paths: ${[...conflicts].join(", ")}.`);
if (partial && ["🧾️receipt.json", "🧾️sources.json"].some(file => existsSync(join(output, file)))) throw Error("Evidence-only staging requires an output without a previous component receipt");
const sources = partial ? undefined : componentSourcesV1(hashes);
console.log(`Recorded ${compiledInputs.length} compiler checksums and ${hashes.size} unique source SHA-256 records. ${historical.size} compiled paths have newer live versions, and ${conflicts.size} have multiple compiled versions.`);

mkdirSync(output, { recursive: true });
const vendor = join(workspace, ".cache/b/p/m/browser/prototype/modules", PREVIEW2_VENDOR_RELATIVE);
if (!existsSync(vendor)) throw Error(`Missing local preview2 vendor ${vendor}`);
const browserModule = join(output, `${base}.js`);
await transpilePluginComponentModulesAsync(wasm, output, base, { repoRoot: workspace, mode, preview2VendorDir: vendor });
rewritePreview2ShimImports(browserModule, vendor);
writeFileSync(join(output, "🟨️.js"), hostShimSource());
const probe = spawnSync("node", ["--v8-pool-size=1", "--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, browserModule], { cwd: workspace, encoding: "utf8", maxBuffer: 12 * 1024 * 1024, timeout: 120_000 });
if (probe.status !== 0) throw Error(probe.stderr || String(probe.error));
const semantic = Buffer.from(probe.stdout.trim(), "base64");
const descriptor = finalizePluginDescriptor(semantic, pluginId);
const rustc = join(run.cargo, "..", process.platform === "win32" ? "rustc.exe" : "rustc");
const version = spawnSync(rustc, ["-vV"], { encoding: "utf8" });
if (version.status !== 0 || !version.stdout.startsWith(run.rustc)) throw Error("Component compiler identity changed");
const toolchain = rustToolchainIdentityFromVersionV1(version.stdout);
async function fileDigest(path: string) {
  const hash = createHash("sha256");
  for await (const chunk of Bun.file(path).stream()) hash.update(chunk);
  return hash.digest("hex");
}
const wasmSha256 = await fileDigest(wasm);
const wasmBytes = statSync(wasm).size;
const semanticDescriptorSha256 = sha(semantic);
const buildLog = await fileDigest(logFile);
const descriptorManifest = JSON.parse(descriptor.json);
if (kind === "flow") parseLocalizedLabelV1(descriptorManifest.manifest.label, "flow manifest label");
writeFileSync(join(output, "🛂️.descriptor.semio"), descriptor.pack);
writeFileSync(join(output, "🔣️.json"), descriptor.json);
writeFileSync(join(output, "🌉️bridge.js"), pluginComponentBridgeSource(base, monolithicComponentTable(descriptorManifest, base)));
writeFileSync(browserModule, rewritePreview2ShimImportSource(readFileSync(browserModule, "utf8"), `../${PREVIEW2_VENDOR_RELATIVE}/`));
const cores = await Promise.all(readdirSync(output).filter(name => /^.+\.core[0-9]*\.wasm$/u.test(name)).map(async name => ({ name, sha256: await fileDigest(join(output, name)), bytes: statSync(join(output, name)).size })));
if (cores.length === 0) throw Error("Transpilation emitted no browser core modules");
if (sources) {
  const receipt = {
    schema: COMPONENT_RECEIPT_SCHEMA_ID, pluginId, packageId, profile: mode, target: "wasm32-wasip2" as const,
    wasmSha256, wasmBytes, semanticDescriptorSha256, toolchain, sourceTreeDigest: sources.sourceTreeDigest,
    provenanceSha256: sha(JSON.stringify({ kind: "native-local-cargo-v1", buildLog, toolchain, sourceTreeDigest: sources.sourceTreeDigest, sourceSeal: sealed?.seal })),
  };
  writeFileSync(join(output, "🧾️receipt.json"), encodeComponentReceiptV1(receipt));
  writeFileSync(join(output, "🧾️sources.json"), encodeComponentSourcesV1(sources));
}
const evidence = {
  kind: "native-local-cargo-evidence-v1", pluginId, packageId, profile: mode, target: "wasm32-wasip2",
  wasmSha256, wasmBytes, semanticDescriptorSha256, toolchain, buildLog, cores, sourceRoot, sourceSeal: sealed?.seal,
  compiledInputs, historical: [...historical], historicalManifests: [...historicalManifests], historicalManifestWitnesses, missing: [...missing], conflicts: [...conflicts],
};
writeFileSync(join(output, "🧾️native-compiler-evidence.json"), JSON.stringify(evidence) + "\n");
console.log(JSON.stringify({ output, wasm: wasmSha256, cores, sources: sources?.sourceTreeDigest ?? null, missing: [...missing], conflicts: [...conflicts] }));
