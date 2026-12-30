import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustCfgMatchesV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const root = resolve(process.argv[2] ?? workspace);
const emitter = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust";
const selected = process.argv.slice(3).filter(arg => arg !== "--compare-live" && arg !== "--budgets" && arg !== "--excess-inputs");
const budgets = process.argv.includes("--budgets");
const compareLive = process.argv.includes("--compare-live");
const excessInputs = process.argv.includes("--excess-inputs");
const boundaryPolicy = budgets ? JSON.parse(await readFile(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"), "utf8")).storage.sourceBoundary : undefined;
const boundary = budgets ? await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts") : undefined;
const observed = new Set();
const wasm = selected[0] === "--wasm";
if (wasm) selected.shift();
const host = { darwin: "macos", linux: "linux", win32: "windows" }[process.platform];
const arch = { arm64: "aarch64", x64: "x86_64" }[process.arch];
if (!wasm && (!host || !arch)) throw new Error("Unsupported host: " + process.platform + "/" + process.arch);
const os = wasm ? "wasi" : host, cpu = wasm ? "wasm32" : arch;
const family = wasm ? "wasm" : os === "windows" ? "windows" : "unix";
const triple = wasm ? "wasm32-wasip2" : cpu + ({ macos: "-apple-darwin", linux: "-unknown-linux-gnu", windows: "-pc-windows-msvc" }[os]);
const compiler = [family, 'target_family="' + family + '"', 'target_os="' + os + '"', 'target_arch="' + cpu + '"', 'target_endian="little"', 'target_pointer_width="' + (wasm ? 32 : 64) + '"'];
if (wasm) compiler.push('target_env="p2"');
const readManifest = path => {
  if (compareLive) observed.add(path);
  return readFile(path, "utf8").then(Bun.TOML.parse);
};
const rootWorkspace = await readManifest(join(root, "Cargo.toml"));
let roots = selected.length ? selected : [join(emitter, "Cargo.toml")];
if (roots.length === 1 && roots[0] === "--sourcing") {
  const { findPluginCargoFiles, parseComponentSourceOwnerV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts");
  roots = findPluginCargoFiles(root).filter(path => /^sourcing(?:$|-module-)/u.test(parseComponentSourceOwnerV1(path, root).pluginId));
  if (roots.length < 2) throw new Error("Missing registered Sourcing components");
}
const manifests = new Map(), pending = roots.map(path => ({ path: resolve(root, path), features: ["default"] }));
const parents = new Map();
while (pending.length) {
  const request = pending.shift();
  const prior = manifests.get(request.path);
  const manifest = prior?.manifest ?? await readManifest(request.path);
  const parent = dirname(request.path), features = prior?.features ?? new Set();
  const before = features.size;
  const add = name => {
    if (features.has(name)) return;
    features.add(name);
    for (const next of manifest.features?.[name] ?? []) add(next);
  };
  for (const feature of request.features) add(feature);
  if (prior && before === features.size) continue;
  manifests.set(request.path, { manifest, features });
  const workspacePath = manifest.package?.workspace === undefined ? root : resolve(parent, manifest.package.workspace);
  const workspace = workspacePath === root ? rootWorkspace : await readManifest(join(workspacePath, "Cargo.toml"));
  const dependencies = { ...manifest["build-dependencies"], ...manifest.dependencies };
  for (const [target, group] of Object.entries(manifest.target ?? {})) {
    const matches = target === triple || (target.startsWith("cfg(") && rustCfgMatchesV1(target.slice(4, -1), compiler));
    if (matches) Object.assign(dependencies, group["build-dependencies"], group.dependencies);
  }
  for (const [name, local] of Object.entries(dependencies)) {
    if (typeof local !== "object" || local.optional && !features.has(name) && !features.has("dep:" + name)) continue;
    const inherited = local.workspace ? workspace.workspace?.dependencies?.[name] : undefined;
    const directory = local.path ? resolve(parent, local.path) : inherited?.path ? resolve(workspacePath, inherited.path) : undefined;
    if (directory === undefined) continue;
    const requested = [...inherited?.features ?? [], ...local.features ?? []];
    if ((local["default-features"] ?? inherited?.["default-features"]) !== false) requested.push("default");
    for (const feature of features) {
      const match = new RegExp("^" + name + "\\??/(.+)$", "u").exec(feature);
      if (match) requested.push(match[1]);
    }
    const path = join(directory, "Cargo.toml");
    if (!parents.has(path) && !roots.some(entry => resolve(root, entry) === path)) parents.set(path, request.path);
    pending.push({ path, features: requested });
  }
}

const analysis = createRustSourceAnalysisV1();
const read = path => readFile(path).then(bytes => {
  if (compareLive) observed.add(path);
  return bytes;
}).catch(error => {
  if (error.code === "ENOENT" || error.code === "ENOTDIR") return null;
  throw error;
});
const faults = [], sizeLimits = [];
const route = path => {
  const chain = [];
  while (path !== undefined && !chain.includes(path)) { chain.push(path); path = parents.get(path); }
  return chain.reverse().map(entry => manifests.get(entry)?.manifest.package.name ?? relative(root, entry));
};
let measured = 0;
for (const [path, { manifest, features }] of manifests) {
  const name = manifest.package.name;
  const parent = dirname(path), actual = [];
  const libraryName = manifest.lib?.name ?? name.replaceAll("-", "_");
  const libraryKind = manifest.lib?.["proc-macro"] ? "proc-macro" : "library";
  if (manifest.lib?.path) actual.push({ input: join(parent, manifest.lib.path), target: libraryName, kind: libraryKind });
  else if (await read(join(parent, "src", "lib.rs")) !== null) actual.push({ input: join(parent, "src", "lib.rs"), target: libraryName, kind: libraryKind });
  for (const bin of manifest.bin ?? []) if (bin.path) actual.push({ input: join(parent, bin.path), target: bin.name ?? name, kind: "binary" });
  if (typeof manifest.package.build === "string") actual.push({ input: join(parent, manifest.package.build), target: "build-script-build", kind: "build-script" });
  if (!actual.length) continue;
  const cfg = [...compiler, ...[...features].filter(name => !name.includes("/") && !name.includes(":")).map(name => `feature="${name}"`)];
  for (const { input, target, kind } of actual) {
    try {
      const files = await readRustSourceClosureV1([input], root, cfg, read, { manifestDirectory: parent, generated() {}, compilerGenerated() {} }, analysis, false);
      measured++;
      if (boundary) {
        const counts = rustSourceCountsV1(files);
        const unit = { manifest: relative(root, path), packageName: name, target, kind };
        const limits = boundary.effectiveCargoSourceBoundaryV1(boundaryPolicy, undefined, unit);
        const excess = boundary.cargoSourceBoundaryExcessV1(limits, counts);
        if (excess.length || boundaryPolicy.unitLimits.some(row => row.manifest === unit.manifest && row.target === target && row.kind === kind)) {
          const inputs = excessInputs && excess.length > 0
            ? files.map(({ path, bytes, activeBytes, kind }) => ({ path, bytes, activeBytes, kind })).sort((a, b) => b.bytes - a.bytes)
            : undefined;
          sizeLimits.push({ ...unit, input: relative(root, input), ...counts, limits, excess, inputs });
        }
      }
    } catch (error) { faults.push({ name, input: relative(root, input), reason: error.message, dependencies: route(path) }); }
  }
}
const differences = [];
if (compareLive) {
  for (const path of [...observed].sort()) {
    const name = relative(root, path);
    if (name.startsWith("../")) continue;
    const [snapshot, live] = await Promise.all([readFile(path), readFile(join(workspace, name)).catch(error => {
      if (error.code === "ENOENT" || error.code === "ENOTDIR") return null;
      throw error;
    })]);
    if (!live || !snapshot.equals(live)) differences.push(name);
  }
}
console.log(JSON.stringify({ root, target: triple, packages: manifests.size, measured, faults, ...(budgets ? {sizeLimits} : {}), ...(compareLive ? { compared: observed.size, differenceCount: differences.length, differences } : {}) }, null, 2));
process.exitCode = faults.length || sizeLimits.some(row => row.excess.length) ? 1 : 0;
