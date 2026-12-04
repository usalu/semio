/** ♻️ Identifies the complete authored graph implementation, its policy authority and its dependency resolution authority. */
import managersV1 from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs";
const javascriptManagerV1 = managersV1.selectedManagerV1("javascript");
import { buildModesV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { createHash } from "node:crypto";
import { lstatSync } from "node:fs";
import { implementationPinnedV1 } from "../../../📥️inputs/🔏️revision/🟨️.mjs";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { observedFs } from "../../../../🏗️build/👁️observation/🟨️.mjs";
import { sectionalDigestV1 } from "../../🕰️generations/🌍️environment/🟨️.mjs";
import sections from "./🧬️schema/🔣️.json" with { type: "json" };
const { existsSync } = observedFs;

/** 🏷️ Names this component as its roster entry does. */
export const component = "revision";
/** 🧷️ The revision this component instance computed first: a pinned invocation keeps it while the Source on disk moves on. */
let loadedRevision;
let readPhysicalSource, TARGET_EXECUTION_SCHEMA, TARGET_CACHE_SCHEMA, COMMAND_INPUT_MODULE, OWNER_ARGUMENTS_MODULE, OBSERVATION_MODULE, CARGO_EXECUTION_MODULE, CARGO_EXECUTION_SCHEMA, SCRIPT_PROVIDER_DESIGNATION, SCRIPT_PROVIDER_DESIGNATION_SCHEMA, BUILD_MODE_MODULE, BUILD_MODE_API, PROJECT_INPUT_MODULE, RUNTIME_COMPONENT_MODULE, SOURCE_INPUT_MODULE, BROWSER_SESSION_MODULE, PLAYGROUND_COMPOSITION_MODULE, NATIVE_HOST_MODULE, COMPONENT_DEPLOYMENT_MODULE, readTaxonomyProjectionV1, LIBRARY_ROOT, buildPath, readBunLockGraph, goManifest, bunLockCacheHash, services;

/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry) {
  ({ readPhysicalSource, TARGET_EXECUTION_SCHEMA, TARGET_CACHE_SCHEMA, COMMAND_INPUT_MODULE, OWNER_ARGUMENTS_MODULE, OBSERVATION_MODULE, CARGO_EXECUTION_MODULE, CARGO_EXECUTION_SCHEMA, SCRIPT_PROVIDER_DESIGNATION, SCRIPT_PROVIDER_DESIGNATION_SCHEMA, BUILD_MODE_MODULE, BUILD_MODE_API, PROJECT_INPUT_MODULE, RUNTIME_COMPONENT_MODULE, SOURCE_INPUT_MODULE, BROWSER_SESSION_MODULE, PLAYGROUND_COMPOSITION_MODULE, NATIVE_HOST_MODULE, COMPONENT_DEPLOYMENT_MODULE, LIBRARY_ROOT, buildPath } = registry.coordinates);
  ({ readTaxonomyProjectionV1 } = registry.sourceAnalyses);
  ({ readBunLockGraph, bunLockCacheHash } = registry.bunLock);
  ({ goManifest } = registry.nativeManifests);
  ({ services } = registry);
}

/** 🗂️ Names the authored files beside the component sources whose bytes the implementation revision covers. */
function implementationFiles() {
  return ["🏗️build/📥️inputs/🔏️revision/🟨️.mjs", "🏗️build/📥️inputs/🔏️revision/🧬️schema/🔣️.json", "🏗️build/🕸️graph/📥️inference/♻️revision/🧬️schema/🔣️.json", "⚡️caching/🔣️policy.json", "🏗️build/🔣️policy.json", "🔣️taxonomy.json", TARGET_EXECUTION_SCHEMA, TARGET_CACHE_SCHEMA, COMMAND_INPUT_MODULE, OWNER_ARGUMENTS_MODULE, OBSERVATION_MODULE, "🏗️build/👁️observation/📥️reuse/🟨️.mjs", "🏗️build/👁️observation/📥️reuse/🧬️schema/🔣️.json", CARGO_EXECUTION_MODULE, CARGO_EXECUTION_SCHEMA, SCRIPT_PROVIDER_DESIGNATION, SCRIPT_PROVIDER_DESIGNATION_SCHEMA, "🏗️build/🕸️graph/📥️inference/🧭️script-inputs/👓️walk-views/🟨️.mjs", "🏗️build/🕸️graph/📥️inference/🧭️script-inputs/👓️walk-views/🔣️.json", "🏗️build/🕸️graph/📥️inference/🧭️script-inputs/👓️walk-views/🧬️schema/🔣️.json", "🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🔌️provider-closures/🟨️.mjs", "🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🔌️provider-closures/🔣️.json", "🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🔌️provider-closures/🧬️schema/🔣️.json", BUILD_MODE_MODULE, BUILD_MODE_API, PROJECT_INPUT_MODULE, "🏗️build/🕸️graph/🚪️admission/🟦️.ts", "🏗️build/🧬️schema/🚪️admission.json", "🏗️build/📥️inputs/📋️data/🟨️.mjs", "🏗️build/📥️inputs/📋️data/📥️load/🟨️.mjs", "🏗️build/📥️inputs/📋️data/🧬️schema/🔣️.json", "🏗️build/📥️inputs/🧮️digest/🟨️.mjs", "🏗️build/📥️inputs/🧮️digest/🔣️schema.json", "🏗️build/📥️inputs/🧮️digest/📥️read/🟨️.mjs", "🏗️build/📥️inputs/🧮️digest/📥️read/🧬️schema/🔣️.json", "🏗️build/📥️inputs/🔒️lock/🟨️.mjs", "🏗️build/📥️inputs/🔒️lock/🔣️schema.json", "🏗️build/📥️inputs/🔒️lock/📥️read/🟨️.mjs", "🏗️build/📥️inputs/💾️storage/🟨️.mjs", "🏗️build/📥️inputs/💾️storage/📒️ledger/🟨️.mjs", "🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json", "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts", "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json", "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/👷️closure-read-worker/🟨️.mjs", "🏗️build/📥️source/🔏️closure/🟢️node/🟨️.mjs", "🏗️build/📥️source/🔏️closure/🟦️.ts", "🏗️build/📥️source/🔏️closure/🧬️schema/🔣️.json", "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/📡️session/🟦️.ts", "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/📡️session/🟨️.mjs", "🏗️build/🕸️graph/🕰️generations/🟨️.mjs", "🏗️build/🕸️graph/🕰️generations/🧱️guards/🟨️.mjs", "🏗️build/🕸️graph/🕰️generations/📖️documents/🟨️.mjs", "🏗️build/🕸️graph/🕰️generations/🧬️schema/🔣️.json", "🏗️build/📥️inputs/🎯️precision/🧬️schema/🔣️.json", "🏗️build/📥️inputs/🦀️resolution/🟦️.ts", "🏗️build/📥️inputs/🦀️resolution/🧬️schema/🔣️.json", "🏗️build/📥️inputs/🦀️resolution/💾️receipt/🟨️.mjs", "⚡️caching/🗃️records/🟦️.ts", "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json", RUNTIME_COMPONENT_MODULE, SOURCE_INPUT_MODULE, BROWSER_SESSION_MODULE, PLAYGROUND_COMPOSITION_MODULE, NATIVE_HOST_MODULE, COMPONENT_DEPLOYMENT_MODULE, "../../../../🔨️modules/🪪️identity/📁️installation/🟨️.mjs", "../../../../🔨️modules/🪪️identity/📁️installation/🧬️schema/🔣️.json","⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/📇️format/🧬️schema/🔣️.json", "🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance/🟨️.mjs", "🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance/🔣️.json", "🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance/🧬️schema/🔣️.json", "🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance/🏃️runners/🟨️.mjs"];
}

/** ✂️ The bytes one authored file adds to the implementation revision: the whole file, or for a declared data file the canonical JSON without the sections nothing of the graph reads, so tuning a capacity number moves neither the revision nor the cache keys that name it. */
function revisionBytesV1(local) {
  const ignore = ignoredSectionsV1(local), bytes = readPhysicalSource(join(LIBRARY_ROOT, local));
  return ignore ? sectionalDigestV1(bytes.toString("utf8"), ignore) : bytes;
}

/** 🔑️ Identifies the complete authored graph implementation and policy authority. */
export function implementationRevision() {
  if (implementationPinnedV1() && loadedRevision !== undefined) return loadedRevision;
  const hash = createHash("sha256");
  for (const path of services.sourceFiles) hash.update(readPhysicalSource(path));
  for (const path of implementationFiles()) hash.update(path === "🔣️taxonomy.json" ? JSON.stringify(readTaxonomyProjectionV1(join(LIBRARY_ROOT, path))) : revisionBytesV1(path));
  hash.update(JSON.stringify(buildModesV1()));
  const digest = hash.digest("hex");
  loadedRevision ??= digest;
  return digest;
}

/** 📁️ The top level sections of a declared data file that nothing of the graph reads, or undefined when the whole file is read. */
const ignoredSectionsV1 = (local) => sections.definitions.Sections.const.files[local.split(sep).join("/")];

/** 📋️ Lists the authored files of the implementation revision as workspace facts of the bytes they have right now; the taxonomy is a data input of the environment and is not listed. */
export function implementationRows() {
  const rows = new Map();
  for (const path of [...services.sourceFiles, ...implementationFiles().filter((entry) => !entry.endsWith("taxonomy.json")).map((entry) => resolve(LIBRARY_ROOT, entry))]) {
    if (rows.has(path)) continue;
    const status = lstatSync(path), bytes = readPhysicalSource(path), ignore = ignoredSectionsV1(relative(LIBRARY_ROOT, path));
    rows.set(path, { kind: "digest", path, fact: { sha256: ignore ? sectionalDigestV1(bytes.toString("utf8"), ignore) : createHash("sha256").update(bytes).digest("hex"), size: status.size, mtimeMs: status.mtimeMs, ...(ignore ? { ignore } : {}) } });
  }
  return [...rows.values()];
}

/** 🧬️ Identifies current dependency resolution authority using only owned immutable source facts.
 * @param {string} workspaceRoot
 * @param {Record<string, { root: string }>} projects
 * @returns {string}
 */
export function dependencyResolutionAuthorityImplementation(workspaceRoot, projects) {
  const hash = createHash("sha256").update(implementationRevision());
  const source = (path) => { hash.update(JSON.stringify(buildPath(relative(workspaceRoot, path)))); hash.update(existsSync(path) ? readPhysicalSource(path) : "\0absent\0"); };
  for (const path of ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/🔣️.json", "Cargo.toml", "go.work", "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🟨️.mjs", "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🕸️dependencies/🟨️.mjs"]) source(join(workspaceRoot, path));
  const recipe = join(workspaceRoot, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools"), manifest = join(recipe, "package.json");
  for (const path of [join(workspaceRoot, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts"), join(recipe, "📜️script.ts"), manifest, join(recipe, javascriptManagerV1.primaryLockName)]) source(path);
  if (existsSync(manifest)) for (const path of [...new Set(Object.values(JSON.parse(readPhysicalSource(manifest)).semio?.toolPatches ?? {}))].sort()) {
    if (typeof path !== "string") throw new Error("Invalid tooling authority patch path");
    const file = resolve(workspaceRoot, path), local = buildPath(relative(workspaceRoot, file));
    if (isAbsolute(local) || local === ".." || local.startsWith("../")) throw new Error("Tooling authority patch must belong to this workspace");
    source(file);
  }
  if (existsSync(join(workspaceRoot, javascriptManagerV1.primaryLockName))) { readBunLockGraph(workspaceRoot); hash.update(bunLockCacheHash()); }
  else hash.update("\0no-bun-lock\0");
  for (const [name, project] of Object.entries(projects).sort(([a], [b]) => a.localeCompare(b))) {
    hash.update(JSON.stringify([name, buildPath(project.root)]));
    for (const filename of ["package.json", "📋️project.json", "Cargo.toml"]) source(join(workspaceRoot, project.root, filename));
    const go = goManifest(project.root, workspaceRoot);
    if (go) source(go);
  }
  return hash.digest("hex");
}
