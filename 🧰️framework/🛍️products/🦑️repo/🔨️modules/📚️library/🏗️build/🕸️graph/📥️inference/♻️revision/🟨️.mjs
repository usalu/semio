/** ♻️ Identifies the complete authored graph implementation, its policy authority and its dependency resolution authority. */
import managersV1 from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs";
const javascriptManagerV1 = managersV1.selectedManagerV1("javascript");
import { buildModesV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { createHash } from "node:crypto";
import { lstatSync } from "node:fs";
import { implementationPinnedV1 } from "../../../📥️inputs/🔏️revision/🟨️.mjs";
import { isAbsolute, join, relative, resolve } from "node:path";
import { observedFs } from "../../../../🏗️build/👁️observation/🟨️.mjs";
import { sectionalDigestV1 } from "../../🕰️generations/🌍️environment/🟨️.mjs";
import {implementationAuthorityFilesV1,ignoredImplementationSectionsV1 as ignoredSectionsV1} from "./📋️roster/🟨️.mjs";
const { existsSync } = observedFs;

/** 🏷️ Names this component as its roster entry does. */
export const component = "revision";
/** 🧷️ The revision this component instance computed first: a pinned invocation keeps it while the Source on disk moves on. */
let loadedRevision;
let readPhysicalSource, LIBRARY_ROOT, buildPath, readTaxonomyProjectionV1, readBunLockGraph, goManifest, bunLockCacheHash, services, coordinates;

/** 🔌️ Binds this component's dependencies from the revision registry once its needs are wired. */
export function wire(registry) {
  coordinates = registry.coordinates;
  ({readPhysicalSource,LIBRARY_ROOT,buildPath}=coordinates);
  ({ readTaxonomyProjectionV1 } = registry.sourceAnalyses);
  ({ readBunLockGraph, bunLockCacheHash } = registry.bunLock);
  ({ goManifest } = registry.nativeManifests);
  ({ services } = registry);
}

/** 🗂️ Names the authored files beside the component sources whose bytes the implementation revision covers. */
function implementationFiles(){return implementationAuthorityFilesV1(); }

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
