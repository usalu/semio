
import { existsSync, lstatSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import cachingPolicy from "../../../⚡️caching/🔣️policy.json" with { type: "json" };
import ownershipPolicy from "../../../🗂️workspaces/🔣️policy.json" with { type: "json" };
import { readBuildOwnerRegistryV1, type BuildOwnerRegistryV1 } from "../🚪️admission/🟦️.ts";
import { updateBuildOwnerRegistryV1 } from "./🔏️writer/🟦️.ts";
import { runToolSyncV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";

/** 📋️ One row of the build owner registry. */
export type OwnerRow = BuildOwnerRegistryV1["owners"][number];

/** 🚫️ The example-collection and generated-directory names the owner discovery excludes, as read from the workspace and caching policies. */
export type OwnerTreePolicy = Readonly<{ collections: readonly string[]; moduleMember: string; generated: readonly string[]; runtimeStateDirectories: readonly string[] }>;

/** 🧾️ The finding kinds of `findOwnerFindings`, mirrored by the `Finding` pattern of `🧬️schema/🧾️owner-consistency.json`. */
export type OwnerFindingKind = "registry-invalid" | "missing-root" | "missing-manifest" | "missing-native-root" | "cargo-row-shadows-project" | "row-in-excluded-tree" | "manifest-not-file" | "name-mismatch" | "package-missing" | "package-stale" | "provider-owner-root" | "provider-source" | "provider-consumer-root" | "project-without-row" | "cargo-without-row";

/** 🔎️ One inconsistency between the registry and the workspace tree. */
export type OwnerFinding = Readonly<{ kind: OwnerFindingKind; detail: string; owner?: string; path?: string }>;

/** 🌲️ The workspace as the consistency law sees it: manifest candidates, file reads, existence and ignore state. */
export interface OwnerTree {
  readonly manifests: readonly string[];
  exists(path: string): boolean;
  file(path: string): boolean;
  tracked(path: string): boolean;
  read(path: string): string | undefined;
  ignored(path: string): boolean;
}

/** 🎯️ One path prefix or several path prefixes that restrict a check or sync to subtrees. */
export type OwnerScope = string | readonly string[];

/** 🔧️ What `syncOwnerRegistry` changed. */
export type OwnerSync = Readonly<{
  registry: BuildOwnerRegistryV1;
  removed: { name: string; root: string; nativeRoots: string[] }[];
  added: string[];
  renamed: { from: string; to: string }[];
  relocated: { name: string; from: string; to: string }[];
  repackaged: string[];
}>;

export const BUILD_OWNER_REGISTRY_FILE = "📋️build-owners.json";
export const OWNER_TREE_POLICY: OwnerTreePolicy = { collections: ownershipPolicy.collections.names, moduleMember: ownershipPolicy.collections.moduleMember, generated: cachingPolicy.generatedDirectories, runtimeStateDirectories: cachingPolicy.runtimeStateDirectories };

const PROJECT = "📋️project.json";
const CARGO = "Cargo.toml";
const at = (root: string, name: string): string => (root === "." ? name : `${root}/${name}`);
const compareBytes = (left: string, right: string): number => Buffer.compare(Buffer.from(left), Buffer.from(right));
const scopesOf = (scope?: OwnerScope): readonly string[] | undefined => (scope === undefined ? undefined : typeof scope === "string" ? [scope] : scope);
const within = (path: string, scope?: OwnerScope): boolean => scopesOf(scope)?.some((prefix) => prefix === "." || path === prefix || path.startsWith(`${prefix}/`)) ?? true;

const inRuntimeState = (path: string, policy: OwnerTreePolicy): boolean => within(path, policy.runtimeStateDirectories);

/** 🪞️ Mirrors the discovery exclusions: the ticket tree, generated directories and example collections outside a module member. */
export function excludedFromOwners(path: string, policy: OwnerTreePolicy): boolean {
  const parts = path.split("/");
  return inRuntimeState(path, policy) || path.startsWith(".🧬semio/") || parts.some((part, index) => policy.generated.includes(part) || (policy.collections.includes(part) && parts[index - 1] !== policy.moduleMember));
}

/** 🦀️ Reads `[package] name` of a Cargo manifest, or undefined for virtual manifests. */
export function cargoPackageName(text: string): string | undefined {
  const section = /^\[package\]\s*$([\s\S]*?)(?=^\[|(?![\s\S]))/m.exec(text);
  return section ? /^name\s*=\s*"([^"]+)"/m.exec(section[1] ?? "")?.[1] : undefined;
}

/** 🪪️ Reads the name a manifest declares, or undefined when it is absent, unreadable or virtual. */
export function ownerManifestName(tree: OwnerTree, manifest: string): string | undefined {
  const text = tree.read(manifest);
  if (text === undefined) return undefined;
  if (manifest.endsWith(CARGO)) return cargoPackageName(text);
  try { return (JSON.parse(text) as { name?: unknown }).name as string | undefined; } catch { return undefined; }
}

/** 📦️ Reads the npm package name declared beside an owner root. */
export function ownerPackageName(tree: OwnerTree, root: string): string | undefined {
  const text = tree.read(at(root, "package.json"));
  if (text === undefined) return undefined;
  try { return (JSON.parse(text) as { name?: string }).name; } catch { return undefined; }
}

/** ✅️ Returns every inconsistency between the registry rows and the tree below `scope`; a scope skips the catalog providers. */
export function findOwnerFindings(registry: BuildOwnerRegistryV1, tree: OwnerTree, policy: OwnerTreePolicy, scope?: OwnerScope): OwnerFinding[] {
  const out: OwnerFinding[] = [];
  const add = (kind: OwnerFindingKind, detail: string, owner?: string, path?: string): void => { out.push({ kind, detail, owner, path }); };
  const covered = new Set(registry.owners.flatMap((owner) => [owner.root, ...(owner.nativeRoots ?? [])]));
  for (const owner of registry.owners.filter((row) => within(row.root, scope))) {
    if (inRuntimeState(owner.manifest, policy)) {
      add("row-in-excluded-tree", "manifest sits in a runtime state directory", owner.name, owner.manifest);
      continue;
    }
    for (const native of owner.nativeRoots ?? []) if (!tree.exists(at(native, CARGO)) && !tree.ignored(native)) add("missing-native-root", `${native}/${CARGO} absent`, owner.name, native);
    if (!tree.exists(owner.root) || !tree.exists(owner.manifest)) {
      if (!tree.ignored(owner.manifest)) add(tree.exists(owner.root) ? "missing-manifest" : "missing-root", tree.exists(owner.root) ? "manifest absent" : "root directory absent", owner.name, tree.exists(owner.root) ? owner.manifest : owner.root);
      continue;
    }
    if (!tree.file(owner.manifest)) add("manifest-not-file", "manifest is not an ordinary file", owner.name, owner.manifest);
    if (owner.manifest.endsWith(CARGO) && tree.exists(at(owner.root, PROJECT))) add("cargo-row-shadows-project", `${PROJECT} beside the Cargo row is ignored by admission`, owner.name, at(owner.root, PROJECT));
    if (excludedFromOwners(owner.manifest, policy)) add("row-in-excluded-tree", "manifest sits in an excluded tree", owner.name, owner.manifest);
    const actual = ownerManifestName(tree, owner.manifest);
    if (actual !== owner.name) add("name-mismatch", `manifest declares ${actual ?? "(unreadable)"}`, owner.name, owner.manifest);
    const declared = ownerPackageName(tree, owner.root);
    if (declared && !owner.packages.includes(declared)) add("package-missing", `package.json declares ${declared}`, owner.name, at(owner.root, "package.json"));
    for (const name of owner.packages) if (name !== declared) add("package-stale", `${name} not declared by package.json`, owner.name, at(owner.root, "package.json"));
  }
  if (scope === undefined) for (const provider of registry.catalogProviders) {
    if (!tree.exists(provider.ownerRoot)) add("provider-owner-root", "absent", undefined, provider.ownerRoot);
    if (!tree.exists(provider.sourcePath)) add("provider-source", "absent", undefined, provider.sourcePath);
    for (const consumer of provider.consumerRoots) if (!tree.exists(consumer)) add("provider-consumer-root", "absent", undefined, consumer);
  }
  const projectDirs = new Set(tree.manifests.filter((path) => basename(path) === PROJECT).map(dirname));
  for (const path of tree.manifests.filter((candidate) => within(candidate, scope) && !excludedFromOwners(candidate, policy))) {
    const directory = dirname(path);
    if (basename(path) === PROJECT) {
      if (!registry.owners.some((owner) => owner.root === directory && owner.manifest === path)) add("project-without-row", "project manifest has no owner row", undefined, path);
    } else if (!projectDirs.has(directory) && !covered.has(directory) && ownerManifestName(tree, path) !== undefined) add("cargo-without-row", "package manifest has no owner row or native root", undefined, path);
  }
  return out;
}

/** 📍️ Inserts `row` at its byte-order position among `owners`. */
function insertOwnerRow(owners: OwnerRow[], row: OwnerRow): void {
  const index = owners.findIndex((other) => compareBytes(other.name, row.name) > 0);
  owners.splice(index < 0 ? owners.length : index, 0, row);
}

/** 🧲️ The rows a tree derives on top of a registry without touching any other row: rows whose manifest vanished (and that git does not track) and rows for the crate or project manifests that have none. */
export type OwnerSettle = Readonly<{ registry: BuildOwnerRegistryV1; added: readonly OwnerRow[]; removed: readonly OwnerRow[] }>;

/** 🧲️ Derives the pure additions and removals of the owner rows from the manifests of `tree` (a removal first, so a moved crate is one removal and one addition; renames, relocations and package edits are left to the canonical sync); the result is validated by the registry reader, so conflicting identities throw instead of being settled. */
export function settleOwnerRegistryRows(registry: BuildOwnerRegistryV1, tree: OwnerTree, policy: OwnerTreePolicy): OwnerSettle {
  const vanished = new Set(findOwnerFindings(registry, tree, policy).filter((finding) => (finding.kind === "missing-root" || finding.kind === "missing-manifest") && !tree.tracked(finding.path!)).map((finding) => finding.owner));
  const removed = registry.owners.filter((owner) => vanished.has(owner.name));
  const kept = readBuildOwnerRegistryV1({ ...registry, owners: registry.owners.filter((owner) => !vanished.has(owner.name)) });
  const grown = syncOwnerRegistry(kept, tree, policy, undefined, true);
  const added = grown.registry.owners.filter((owner) => grown.added.includes(owner.name));
  return { registry: grown.registry, added, removed };
}

/** 🚀️ What {@link publishSettledOwnerRows} did to the live registry. */
export type OwnerSettlePublication = Readonly<{ added: readonly string[]; removed: readonly string[]; changed: boolean }>;

/** 🚀️ Applies a derived settle to the live registry file under the registry lock and the compare-and-swap of the shared writer (the file is replaced only while it still holds the bytes that were read, otherwise the delta is applied again to the new bytes, so a peer's write is never clobbered): a row is added only while the live tree still holds its manifest with the same name and no live row takes its name or root, a row is removed only while it is byte for byte the row that was derived and its manifest is still gone and untracked, and nothing else changes. */
export function publishSettledOwnerRows(repoRoot: string, settle: Pick<OwnerSettle, "added" | "removed">, policy: OwnerTreePolicy = OWNER_TREE_POLICY): OwnerSettlePublication {
  const file = join(repoRoot, BUILD_OWNER_REGISTRY_FILE), scope = [...settle.added, ...settle.removed].map((row) => row.root);
  if (scope.length === 0) return { added: [], removed: [], changed: false };
  return updateBuildOwnerRegistryV1(file, (source) => {
    const registry = readBuildOwnerRegistryV1(JSON.parse(source)), tree = readOwnerTree(repoRoot, policy, scope);
    const removed = settle.removed.filter((row) => registry.owners.some((owner) => JSON.stringify(owner) === JSON.stringify(row)) && !(tree.exists(row.root) && tree.exists(row.manifest)) && !tree.tracked(row.root));
    const owners = registry.owners.filter((owner) => !removed.some((row) => row.name === owner.name));
    const added: string[] = [];
    for (const row of settle.added) {
      if (owners.some((owner) => owner.name === row.name || owner.root === row.root || owner.nativeRoots?.includes(row.root)) || excludedFromOwners(row.manifest, policy) || ownerManifestName(tree, row.manifest) !== row.name) continue;
      insertOwnerRow(owners, { ...row, packages: row.packages.filter((name) => !owners.some((owner) => owner.packages.includes(name))) });
      added.push(row.name);
    }
    const value = { added, removed: removed.map((row) => row.name), changed: added.length + removed.length > 0 };
    return { value, text: value.changed ? `${JSON.stringify(readBuildOwnerRegistryV1({ ...registry, owners }), null, 2)}\n` : undefined };
  });
}

/** 📚️ Brings the rows below `scope` in line with the tree (with `additionsOnly` it only adds the rows that are missing and touches no other row): rows of vanished modules are dropped only when no manifest exists and git tracks no file at the missing path (a tracked path that is merely absent is a concurrent move in progress), the Cargo packages under their native roots become rows of their own, rows whose module moved follow it, rows take the name and package list their manifest declares, Cargo rows beside a project manifest hand over to it, and every unregistered module gets a row at its byte-order position. */
export function syncOwnerRegistry(registry: BuildOwnerRegistryV1, tree: OwnerTree, policy: OwnerTreePolicy, scope?: OwnerScope, additionsOnly = false): OwnerSync {
  const findings = findOwnerFindings(registry, tree, policy, scope).filter((finding) => !additionsOnly || finding.kind === "project-without-row" || finding.kind === "cargo-without-row");
  const owners = structuredClone(registry.owners);
  const missing = findings.filter((finding) => finding.kind === "missing-root" || finding.kind === "missing-manifest");
  const gone = new Set(missing.map((finding) => finding.owner));
  const runtimeOwners = new Set(findings.filter((finding) => finding.kind === "row-in-excluded-tree" && inRuntimeState(finding.path!, policy)).map((finding) => finding.owner));
  const absent = new Set(missing.filter((finding) => !tree.tracked(finding.path!)).map((finding) => finding.owner));
  const found: { path: string; root: string; name: string }[] = findings.filter((finding) => finding.kind === "project-without-row" || finding.kind === "cargo-without-row").map((finding) => ({ path: finding.path!, root: dirname(finding.path!), name: ownerManifestName(tree, finding.path!) })).filter((entry): entry is { path: string; root: string; name: string } => entry.name !== undefined);
  const claimed = new Set<string>();
  const removed: OwnerSync["removed"] = [], relocated: OwnerSync["relocated"] = [], renamed: OwnerSync["renamed"] = [], repackaged: string[] = [], added: string[] = [];
  const place = (row: OwnerRow): void => insertOwnerRow(owners, row);
  const taken = (name: string, except: OwnerRow): boolean => owners.some((other) => other !== except && other.name === name);
  for (const owner of [...owners]) {
    const runtimeState = runtimeOwners.has(owner.name);
    if (!runtimeState && !gone.has(owner.name)) continue;
    const target = runtimeState ? undefined : found.find((entry) => entry.name === owner.name && !claimed.has(entry.path));
    if (!target) {
      if (!runtimeState && !absent.has(owner.name)) continue;
      owners.splice(owners.indexOf(owner), 1);
      removed.push({ name: owner.name, root: owner.root, nativeRoots: [...owner.nativeRoots ?? []] });
      for (const native of owner.nativeRoots ?? []) for (const manifest of [at(native, PROJECT), at(native, CARGO)]) {
        const name = tree.exists(manifest) && !excludedFromOwners(manifest, policy) ? ownerManifestName(tree, manifest) : undefined;
        if (name !== undefined) { found.push({ path: manifest, root: native, name }); break; }
      }
      continue;
    }
    claimed.add(target.path);
    const from = owner.root;
    owner.root = target.root;
    owner.manifest = target.path;
    if (owner.nativeRoots) owner.nativeRoots = owner.nativeRoots.map((native) => (native === from ? target.root : native.startsWith(`${from}/`) ? at(target.root, native.slice(from.length + 1)) : native));
    relocated.push({ name: owner.name, from, to: target.root });
  }
  for (const owner of [...owners].filter((row) => !additionsOnly && within(row.root, scope) && tree.exists(row.manifest))) {
    const sibling = owner.manifest.endsWith(CARGO) ? at(owner.root, PROJECT) : undefined;
    const handover = sibling !== undefined ? ownerManifestName(tree, sibling) : undefined;
    if (sibling !== undefined && handover !== undefined && !taken(handover, owner)) owner.manifest = sibling;
    const name = ownerManifestName(tree, owner.manifest);
    if (name !== undefined && name !== owner.name && !taken(name, owner)) {
      const from = owner.name;
      owners.splice(owners.indexOf(owner), 1);
      owner.name = name;
      place(owner);
      renamed.push({ from, to: name });
    }
    const declared = ownerPackageName(tree, owner.root);
    const packages = declared && !owners.some((other) => other !== owner && other.packages.includes(declared)) ? [declared] : declared ? owner.packages : [];
    if (JSON.stringify(packages) !== JSON.stringify(owner.packages)) { owner.packages = packages; repackaged.push(owner.name); }
  }
  for (const entry of found) {
    if (claimed.has(entry.path) || owners.some((owner) => owner.name === entry.name || owner.root === entry.root || owner.nativeRoots?.includes(entry.root))) continue;
    const declared = ownerPackageName(tree, entry.root);
    place({ name: entry.name, root: entry.root, manifest: entry.path, packages: declared && !owners.some((owner) => owner.packages.includes(declared)) ? [declared] : [] });
    added.push(entry.name);
  }
  return { registry: readBuildOwnerRegistryV1({ ...registry, owners }), removed, added, renamed, relocated, repackaged };
}

/** 🧠️ Builds an in-memory tree from a path-to-text map, a list of ignored path prefixes and a list of path prefixes that git tracks even when the file is absent; the language-agnostic fixtures run on it. */
export function memoryOwnerTree(files: Readonly<Record<string, string>>, policy: OwnerTreePolicy, ignored: readonly string[] = [], tracked: readonly string[] = []): OwnerTree {
  const paths = Object.keys(files);
  const under = (path: string, prefix: string): boolean => path === prefix || path.startsWith(`${prefix}/`);
  return {
    manifests: paths.filter((path) => [PROJECT, CARGO].includes(basename(path)) && !excludedFromOwners(path, policy)).sort(compareBytes),
    exists: (path) => path === "." || path in files || paths.some((candidate) => candidate.startsWith(`${path}/`)),
    file: (path) => path in files,
    tracked: (path) => tracked.some((prefix) => under(prefix, path) || under(path, prefix)),
    read: (path) => files[path],
    ignored: (path) => ignored.some((prefix) => under(path, prefix)),
  };
}

/** 🌳️ Whether `root` is itself a git work tree root: a directory below another repository (a scratch workspace inside the cache) must not borrow that repository's listing, ignore rules or tracking. */
function ownsGitWorkTreeV1(root: string): boolean {
  const top = runToolSyncV1("git", ["rev-parse", "--show-prefix"], { cwd: root });
  return top.status === 0 && top.stdout.toString("utf8").trim() === "";
}

function listManifests(root: string, policy: OwnerTreePolicy, scope?: OwnerScope): string[] {
  const scopes = scopesOf(scope);
  const listed = ownsGitWorkTreeV1(root) ? runToolSyncV1("git", ["ls-files", "-z", "-c", "-o", "--exclude-standard", ...(scopes && !scopes.includes(".") ? ["--", ...scopes.map((prefix) => `:(literal)${prefix}`)] : [])], { cwd: root, maxBuffer: 1 << 29 }) : { status: 1, stdout: Buffer.alloc(0) };
  const names = [PROJECT, CARGO];
  if (listed.status === 0) return listed.stdout.toString("utf8").split("\0").filter((path) => names.includes(basename(path)) && !excludedFromOwners(path, policy) && existsSync(join(root, path))).sort(compareBytes);
  const found: string[] = [];
  const walk = (directory: string): void => {
    let entries: import("node:fs").Dirent[] = [];
    try { entries = readdirSync(join(root, directory), { withFileTypes: true }); } catch (error) { if (!["ENOENT", "ENOTDIR"].includes((error as NodeJS.ErrnoException).code ?? "")) throw error; }
    for (const entry of entries) {
      const path = at(directory, entry.name);
      if (entry.isDirectory()) { if (!policy.generated.includes(entry.name) && !excludedFromOwners(`${path}/`, policy)) walk(path); } else if (names.includes(entry.name) && !excludedFromOwners(path, policy)) found.push(path);
    }
  };
  for (const prefix of scopes ?? ["."]) walk(prefix);
  return [...new Set(found)].sort(compareBytes);
}

/** 💽️ Reads the workspace below `root` from the file system; git lists the manifest candidates and decides ignore state, and a directory that is not itself a git work tree root (a scratch directory inside another repository included) is walked instead. */
export function readOwnerTree(root: string, policy: OwnerTreePolicy = OWNER_TREE_POLICY, scope?: OwnerScope): OwnerTree {
  const owned = ownsGitWorkTreeV1(root);
  const ignoredCache = new Map<string, boolean>();
  const trackedCache = new Map<string, boolean>();
  return {
    manifests: listManifests(root, policy, scope),
    exists: (path) => existsSync(join(root, path)),
    file: (path) => { const facts = lstatSync(join(root, path), { throwIfNoEntry: false }); return facts !== undefined && facts.isFile(); },
    tracked: (path) => {
      if (!owned) return false;
      if (!trackedCache.has(path)) { const listed = runToolSyncV1("git", ["ls-files", "-z", "-c", "--", `:(literal)${path}`], { cwd: root, maxBuffer: 1 << 29 }); trackedCache.set(path, listed.status === 0 && listed.stdout.length > 0); }
      return trackedCache.get(path)!;
    },
    read: (path) => { try { return readFileSync(join(root, path), "utf8"); } catch { return undefined; } },
    ignored: (path) => {
      if (!owned) return false;
      if (!ignoredCache.has(path)) ignoredCache.set(path, runToolSyncV1("git", ["-c", "core.fsmonitor=false", "check-ignore", "-q", "--", path], { cwd: root }).status === 0);
      return ignoredCache.get(path)!;
    },
  };
}

/** ⚖️ Checks the registry file below `repoRoot` and returns its findings; an invalid registry is the one finding. */
export function checkBuildOwnerRegistry(repoRoot: string, scope?: OwnerScope, policy: OwnerTreePolicy = OWNER_TREE_POLICY): { owners: number; findings: OwnerFinding[] } {
  let registry: BuildOwnerRegistryV1;
  try { registry = readBuildOwnerRegistryV1(JSON.parse(readFileSync(join(repoRoot, BUILD_OWNER_REGISTRY_FILE), "utf8"))); } catch (error) { return { owners: 0, findings: [{ kind: "registry-invalid", detail: (error as Error).message, path: BUILD_OWNER_REGISTRY_FILE }] }; }
  return { owners: registry.owners.length, findings: findOwnerFindings(registry, readOwnerTree(repoRoot, policy, scope), policy, scope) };
}

/** 🚚️ Names the subtrees an applied move plan can have changed owners in: the directories of every moved owner or package manifest on either side, collapsed to the outermost ones, or the whole workspace when more than `limit` remain. */
export function moveOwnerScopes(moves: readonly Readonly<{ sourcePath: string; destinationPath: string }>[], limit = 256): string[] {
  const names = [PROJECT, CARGO, "package.json"];
  const directories = [...new Set(moves.flatMap((move) => [move.sourcePath, move.destinationPath]).filter((path) => names.includes(basename(path))).map(dirname))].sort(compareBytes);
  const outermost = directories.filter((path, index) => !directories.slice(0, index).some((prefix) => prefix === "." || path.startsWith(`${prefix}/`)));
  return outermost.length > limit ? ["."] : outermost;
}

/** 🔄️ Re-reads the registry file at call time because peers edit it concurrently (identical rows that a line merge of two machines left behind merge into one and the file is rewritten canonical, conflicting rows refuse with the owner collision error), syncs the rows below `scope` (with `additionsOnly` only adds missing rows), replaces the file atomically when anything changed and lists the findings that remain (catalog providers are authored, not synced; native roots follow their row). A write runs under the registry lock of this machine; a hand edit that still lands between its read and its rename is detected and the reconciliation runs again on the new file, so a peer's write is never lost and never fails the caller. */
export function reconcileBuildOwnerRegistry(repoRoot: string, options: { scope?: OwnerScope; write: boolean; additionsOnly?: boolean }, policy: OwnerTreePolicy = OWNER_TREE_POLICY): OwnerSync & { changed: boolean; findings: OwnerFinding[] } {
  const file = join(repoRoot, BUILD_OWNER_REGISTRY_FILE);
  const plan = (source: string): { value: OwnerSync & { changed: boolean; findings: OwnerFinding[] }; text?: string } => {
    const registry = readBuildOwnerRegistryV1(JSON.parse(source));
    const tree = readOwnerTree(repoRoot, policy, options.scope);
    const result = syncOwnerRegistry(registry, tree, policy, options.scope, options.additionsOnly === true);
    const changed = JSON.stringify(result.registry) !== JSON.stringify(JSON.parse(source));
    return { value: { ...result, changed, findings: findOwnerFindings(result.registry, tree, policy, options.scope) }, text: changed && options.write ? `${JSON.stringify(result.registry, null, 2)}\n` : undefined };
  };
  return options.write ? updateBuildOwnerRegistryV1(file, plan) : plan(readFileSync(file, "utf8")).value;
}

/** 🔎️ Why the registry cannot give the native root `path` a row of its own, in one line for the refusal of a read: the manifest is absent, virtual, in an excluded tree, its package name belongs to another row, the root is only the native root of another row, or nothing stands in the way. */
export function explainOwnerlessRoot(repoRoot: string, path: string, policy: OwnerTreePolicy = OWNER_TREE_POLICY): string {
  const manifest = at(path, CARGO), tree = readOwnerTree(repoRoot, policy, path);
  if (!tree.exists(manifest)) return `${manifest} is absent`;
  const name = ownerManifestName(tree, manifest);
  if (name === undefined) return `${manifest} declares no [package] name (virtual, unreadable or half written)`;
  if (excludedFromOwners(manifest, policy)) return `${manifest} lies in a tree the owner discovery excludes`;
  const registry = readBuildOwnerRegistryV1(JSON.parse(readFileSync(join(repoRoot, BUILD_OWNER_REGISTRY_FILE), "utf8")));
  const same = registry.owners.find((owner) => owner.name === name && owner.root !== path);
  if (same) return `the package name ${name} already belongs to the row at ${same.root}`;
  const host = registry.owners.find((owner) => owner.nativeRoots?.includes(path));
  if (host) return `${path} is only the native root of ${host.name} and has no row of its own`;
  if (registry.owners.some((owner) => owner.root === path)) return `the row of ${name} exists; the read that failed did not see it`;
  return `nothing stands in the way of a row for ${name}`;
}

/** 🧱️ The crate manifests without any owner row, as the consistency law sees them: one manifest listing and no per-row check, the cheap check for every tool that writes crate manifests. */
export function ownerlessCrateManifests(repoRoot: string, scope?: OwnerScope, policy: OwnerTreePolicy = OWNER_TREE_POLICY): string[] {
  const registry = readBuildOwnerRegistryV1(JSON.parse(readFileSync(join(repoRoot, BUILD_OWNER_REGISTRY_FILE), "utf8")));
  const tree = readOwnerTree(repoRoot, policy, scope);
  const rows = new Set(registry.owners.flatMap((owner) => [owner.root, ...(owner.nativeRoots ?? [])]));
  const projects = new Set(tree.manifests.filter((path) => basename(path) === PROJECT).map(dirname));
  return tree.manifests.filter((path) => basename(path) === CARGO && within(path, scope) && !excludedFromOwners(path, policy) && !projects.has(dirname(path)) && !rows.has(dirname(path)) && ownerManifestName(tree, path) !== undefined);
}
