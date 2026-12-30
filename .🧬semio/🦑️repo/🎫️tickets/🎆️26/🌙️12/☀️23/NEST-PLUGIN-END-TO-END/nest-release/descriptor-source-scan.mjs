import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const [metadataPath, sourcePath, mode, enforcement] = process.argv.slice(2);
const component = mode === "--component";
const enforceBoundaries = enforcement === "--enforce-boundaries";
assert.ok(enforcement === undefined || (component && enforceBoundaries), "Boundary enforcement is available for the component scan.");
assert.ok(metadataPath && sourcePath, "Provide Cargo metadata and a source checkout.");
const root = resolve(sourcePath);
const readerPath = resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
const { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } = await import(pathToFileURL(readerPath).href);
const boundaryRules = enforceBoundaries ? await import(pathToFileURL(join(dirname(readerPath), "🎟️admission/🟦️.ts")).href) : undefined;
const sourceBoundary = enforceBoundaries ? JSON.parse(await readFile(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")).storage.sourceBoundary : undefined;
const output = await readFile(metadataPath, "utf8");
const metadataLine = output.split("\n").find(line => line.startsWith('{"packages":'));
assert.ok(metadataLine, "Cargo metadata must contain its JSON package inventory.");
const metadata = JSON.parse(metadataLine);
const packages = metadata.packages.filter(pkg => pkg.source === null);
const manifests = new Map(packages.map(pkg => [pkg.manifest_path, pkg]));
const ids = new Map(packages.map(pkg => [pkg.id, pkg]));
const resolved = new Map((metadata.resolve?.nodes ?? []).map(node => [node.id, node]));
const rootPackage = component ? "semio-hub-nest-component" : "semio-plugin-describe";
const descriptor = packages.find(pkg => pkg.name === rootPackage);
assert.ok(descriptor, `${rootPackage} is missing from the workspace inventory.`);
const metadataSource = component ? dirname(metadata.workspace_root) : metadata.workspace_root;

const crateKinds = new Set(["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro", "custom-build"]);
const nativeCfg = [
  "unix", 'target_family="unix"', 'target_arch="aarch64"', 'target_vendor="apple"', 'target_os="macos"',
  'target_env=""', 'target_endian="little"', 'target_pointer_width="64"',
  'target_has_atomic="8"', 'target_has_atomic="16"', 'target_has_atomic="32"', 'target_has_atomic="64"', 'target_has_atomic="ptr"',
];
const wasiCfg = [
  'target_family="wasm"', 'target_arch="wasm32"', 'target_vendor="unknown"', 'target_os="wasi"',
  'target_env="p2"', 'target_endian="little"', 'target_pointer_width="32"',
  'target_has_atomic="8"', 'target_has_atomic="16"', 'target_has_atomic="32"', 'target_has_atomic="64"', 'target_has_atomic="ptr"',
  'panic="abort"',
];
const analysis = createRustSourceAnalysisV1();
const queue = [descriptor];
const seen = new Set();
const refused = [];
const aboveDefault = [];
const excess = [];
let scanned = 0;
const readSource = async (path) => {
  try {
    return await readFile(path);
  } catch (error) {
    if (error.code === "ENOENT") return null;
    throw error;
  }
};

function localSource(path) {
  const name = relative(metadataSource, path);
  assert.ok(!isAbsolute(name) && name !== ".." && !/^\.\.[\\/]/.test(name), "Package source must stay inside the workspace.");
  return join(root, name);
}

for (const pkg of queue) {
  if (seen.has(pkg.id)) continue;
  seen.add(pkg.id);
  const node = resolved.get(pkg.id);
  const deps = node
    ? node.deps.filter(dep => dep.dep_kinds.some(kind => kind.kind !== "dev")).map(dep => ids.get(dep.pkg))
    : pkg.dependencies.filter(dep => dep.kind !== "dev" && dep.path).map(dep => manifests.get(join(dep.path, "Cargo.toml")));
  for (const dep of deps) if (dep && !seen.has(dep.id)) queue.push(dep);
  const targets = pkg.targets.filter(target => target.kind.some(kind => crateKinds.has(kind)) || (pkg === descriptor && target.name === "semio-plugin-describe"));
  if (!targets.length) continue;
  const features = (node?.features ?? pkg.features.default ?? []).map(feature => "feature=" + JSON.stringify(feature));
  const manifestPath = localSource(pkg.manifest_path);
  const ownBoundary = enforceBoundaries ? Bun.TOML.parse(await readFile(manifestPath, "utf8")).package?.metadata?.semio?.["rust-source-boundary"] : undefined;
  const owner = { manifestDirectory: dirname(manifestPath), generated() {}, compilerGenerated() {} };
  const sets = component ? targets.map(target => [target]) : [targets];
  for (const set of sets) {
    const useWasi = component && !set[0].kind.some(kind => kind === "proc-macro" || kind === "custom-build");
    const cfg = (useWasi ? wasiCfg : nativeCfg).concat(features);
    try {
      const sources = await readRustSourceClosureV1(set.map(target => localSource(target.src_path)), root, cfg, readSource, owner, analysis, false);
      const counts = rustSourceCountsV1(sources);
      if (boundaryRules) {
        const { kind: targetKinds, name: target } = set[0];
        const kind = targetKinds.includes("proc-macro") ? "proc-macro" : targetKinds.includes("custom-build") ? "build-script" : targetKinds.includes("bin") ? "binary" : "library";
        const manifest = relative(root, manifestPath).split(sep).join("/");
        const limits = boundaryRules.effectiveCargoSourceBoundaryV1(sourceBoundary, ownBoundary, { manifest, packageName: pkg.name, target, kind });
        const exceeded = boundaryRules.cargoSourceBoundaryExcessV1(limits, counts);
        if (exceeded.length) excess.push({ package: pkg.name, target, kind, exceeded, limits, ...counts });
      }
      if (component && (counts.bytes > 262144 || counts.lines > 4000 || counts.files > 32)) {
        aboveDefault.push({ package: pkg.name, target: set[0].name, cfg: useWasi ? "wasi" : "host", ...counts });
      } else if (counts.lines > 4000) {
        refused.push({ package: pkg.name, error: "Source line limit", lines: counts.lines });
      }
      scanned++;
    } catch (error) {
      refused.push({ package: pkg.name, target: set[0].name, error: error.message, details: error.payload ?? error.values });
    }
  }
}

console.log(JSON.stringify({ kind: metadata.resolve ? "resolved-metadata" : "manifest-paths", scanned, refused, ...(component ? { aboveDefault } : {}), ...(enforceBoundaries ? { excess } : {}) }, null, 2));
if (refused.length || excess.length) process.exitCode = 1;
