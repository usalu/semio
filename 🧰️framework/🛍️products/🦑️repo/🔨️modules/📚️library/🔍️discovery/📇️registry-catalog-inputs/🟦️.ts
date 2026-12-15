import { ephemeralMap } from "../../../../../../🔨️modules/🫧️transient/🟦️.ts";

import { closeSync, mkdtempSync, openSync, readSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import type { Taxonomy } from "../📑️taxonomy-document/🟦️.ts";
import { tomlTableBody } from "../🪧️owner-markers/🟦️.ts";
import { TranspilerV1 } from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import { runToolSyncV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";

/** 🌳️ Logical preimage filesystem used equally by catalog generation and transaction revalidation. */
export interface RegistryCatalogInputView {
  entries(path: string): readonly { readonly name: string; readonly nodeKind: "file" | "directory" | "symlink" }[];
  kind(path: string): "file" | "directory" | "symlink" | null;
  readText(path: string): string;
  readBytes(path: string): Uint8Array;
}

/** 🔮️ Read-only post-operation inputs for one explicitly registered preview owner. */
export interface GeneratorInputProjection<ContractId extends "plugin-registry" | "wgpu-frame-worker" = "plugin-registry" | "wgpu-frame-worker"> {
  readonly contractId: ContractId;
  readonly schemaVersion: 1;
  readonly moves: readonly { readonly sourcePath: string; readonly destinationPath: string; readonly nodeKind: "file" | "symlink" }[];
  readonly edits: readonly { readonly path: string; readonly bytesBase64: string }[];
  readonly removals: readonly string[];
}

/** 📇️ Registry projection keeps its exact producer identity on the shared input grammar. */
export type RegistryCatalogProjection = GeneratorInputProjection<"plugin-registry">;

/** 🔐️ Validates bounded stdin data before any projected path can reach the filesystem. */
export function parseRegistryCatalogProjection(content: string, taxonomy: Taxonomy): RegistryCatalogProjection {
  return parseGeneratorInputProjection(content, taxonomy, "plugin-registry");
}

/** 🛂️ Validates exact producer identity and bounded leaf operations before any filesystem read. */
export function parseGeneratorInputProjection<ContractId extends GeneratorInputProjection["contractId"]>(content: string, taxonomy: Taxonomy, contractId: ContractId): GeneratorInputProjection<ContractId> {
  const authority = contractId === "plugin-registry" ? taxonomy.generatorContracts[contractId]?.inputDiscovery?.previewInput : contractId === "wgpu-frame-worker" ? taxonomy.generatorContracts[contractId]?.packageGeneration?.previewInput : undefined;
  const protocol = contractId === "plugin-registry" ? "registry-projected-inputs-v1" : "package-projected-inputs-v1";
  if (!authority || authority.protocol !== protocol || Buffer.byteLength(content) > authority.maxBytes) throw new Error("Generator projected input payload exceeds its declared authority.");
  const value = JSON.parse(content) as GeneratorInputProjection<ContractId>;
  const keys = (row: unknown, expected: readonly string[]): boolean => Boolean(row && typeof row === "object" && !Array.isArray(row) && Object.keys(row).sort().join("\0") === [...expected].sort().join("\0"));
  const path = (value: unknown): value is string => typeof value === "string" && value.length > 0 && value === value.normalize("NFC") && !value.includes("\\") && !value.includes("\0") && !value.startsWith("/") && !/^[A-Za-z]:/u.test(value) && value.split("/").every((part) => part && part !== "." && part !== "..") && !Object.values(taxonomy.pathExclusions).some((entry) => { const prefix = entry.path.replace(/\/+$/u, ""); return value === prefix || value.startsWith(prefix + "/"); });
  if (!keys(value, ["contractId", "schemaVersion", "moves", "edits", "removals"]) || value.contractId !== contractId || value.schemaVersion !== 1 || !Array.isArray(value.moves) || !Array.isArray(value.edits) || !Array.isArray(value.removals) || value.moves.length + value.edits.length + value.removals.length > authority.maxOperations) throw new Error("Generator projected input payload has unsupported shape or operation count.");
  const sources = new Set<string>(), destinations = new Set<string>(), edits = new Set<string>(), removals = new Set<string>();
  for (const move of value.moves) {
    if (!keys(move, ["sourcePath", "destinationPath", "nodeKind"]) || !path(move.sourcePath) || !path(move.destinationPath) || move.sourcePath === move.destinationPath || !["file", "symlink"].includes(move.nodeKind) || sources.has(move.sourcePath) || destinations.has(move.destinationPath)) throw new Error("Registry projected move is invalid or duplicated.");
    sources.add(move.sourcePath); destinations.add(move.destinationPath);
  }
  for (const edit of value.edits) {
    if (!keys(edit, ["path", "bytesBase64"]) || !path(edit.path) || typeof edit.bytesBase64 !== "string" || Buffer.from(edit.bytesBase64, "base64").toString("base64") !== edit.bytesBase64 || edits.has(edit.path)) throw new Error("Registry projected edit is invalid or duplicated.");
    edits.add(edit.path);
  }
  for (const removal of value.removals) {
    if (!path(removal) || removals.has(removal) || sources.has(removal) || destinations.has(removal)) throw new Error("Registry projected removal is invalid or overlaps a move.");
    removals.add(removal);
  }
  return value;
}

export const gitlinkBoundaryCache = ephemeralMap<string, ReadonlySet<string>>("framework.products.repo.modules.lib.discovery.component.ts.gitlinkBoundaryCache");

/** 🪢️ Collects the stage-zero `160000` rows of a NUL separated `git ls-files --stage` listing read from `descriptor` in fixed chunks, so only the gitlinks themselves, never the whole index, are held in memory. */
function gitlinkRowsV1(descriptor: number): Set<string> {
  const found = new Set<string>(), mode = Buffer.from("160000 "), chunk = Buffer.allocUnsafe(1 << 20);
  const take = (row: Buffer): void => {
    if (row.length < mode.length || !row.subarray(0, mode.length).equals(mode)) return;
    const text = row.toString("utf8"), tab = text.indexOf("\t");
    if (tab >= 0 && text.slice(0, tab).split(" ")[2] === "0") found.add(text.slice(tab + 1).normalize("NFC"));
  };
  let carry: Buffer = Buffer.alloc(0), position = 0;
  for (let read = readSync(descriptor, chunk, 0, chunk.length, position); read > 0; position += read, read = readSync(descriptor, chunk, 0, chunk.length, position)) {
    const data = carry.length === 0 ? chunk.subarray(0, read) : Buffer.concat([carry, chunk.subarray(0, read)]);
    let start = 0;
    for (let end = data.indexOf(0, start); end >= 0; end = data.indexOf(0, start)) { take(data.subarray(start, end)); start = end + 1; }
    carry = Buffer.from(data.subarray(start));
  }
  take(carry);
  return found;
}

/** 🧷️ Stage-zero `160000` index entries are retained terminal repository boundaries — leaves, never descended; the listing goes through a scratch file and is scanned in chunks, so a worktree of a million paths never becomes one string. */
export function registryCatalogGitlinkBoundaries(repoRoot: string): ReadonlySet<string> {
  const cached = gitlinkBoundaryCache.get(repoRoot);
  if (cached) return cached;
  let boundaries: ReadonlySet<string>;
  const scratch = mkdtempSync(join(tmpdir(), "semio-gitlinks-"));
  try {
    const descriptor = openSync(join(scratch, "stage"), "w+");
    try {
      runToolSyncV1("git", ["-c", "core.fsmonitor=false", "ls-files", "--stage", "-z"], { check: true, cwd: repoRoot, stdio: ["ignore", descriptor, "ignore"] });
      boundaries = gitlinkRowsV1(descriptor);
    } finally { closeSync(descriptor); }
  } catch { boundaries = new Set(); }
  finally { rmSync(scratch, { recursive: true, force: true }); }
  gitlinkBoundaryCache.set(repoRoot, boundaries);
  return boundaries;
}

/** 🧭️ What the git index knows about the directory tree: every directory holding tracked content, and the subset that is an owner or an ancestor of one (it has a `packagesDirName` directory at or beneath it). */
export type RegistryCatalogOwnerIndex = Readonly<{ known: ReadonlySet<string>; candidates: ReadonlySet<string> }>;

/** 📚️ Derives the {@link RegistryCatalogOwnerIndex} from one `git ls-files --cached` listing (a sorted index read, no working-tree walk), so a catalog walk can skip every tracked directory without an owner beneath it and still read each directory the index does not know. `undefined` when no listing is available, which obliges the caller to walk the whole tree. The index only prunes: each directory it admits is still read and verified through the no-follow view, and a directory it has never seen is always walked. @see https://git-scm.com/docs/git-ls-files */
export function registryCatalogOwnerIndex(repoRoot: string, packagesDirName: string): RegistryCatalogOwnerIndex | undefined {
  let stdout: string;
  try {
    stdout = runToolSyncV1("git", ["-c", "core.fsmonitor=false", "ls-files", "-z", "--cached"], { check: true, cwd: repoRoot, encoding: "utf8", maxBuffer: 1024 * 1024 * 1024, stdio: ["ignore", "pipe", "ignore"] }).stdout;
  } catch { return undefined; }
  const marker = `/${packagesDirName}/`, known = new Set<string>([""]), candidates = new Set<string>([""]);
  const include = (into: Set<string>, directory: string): void => {
    for (let current = directory; current !== "" && !into.has(current); current = current.slice(0, Math.max(0, current.lastIndexOf("/")))) into.add(current);
  };
  let previousDirectory = "", previousOwner = "";
  for (const row of stdout.split("\0")) {
    if (!row || row.charCodeAt(0) === 46) continue;
    const slash = row.lastIndexOf("/"), directory = slash < 0 ? "" : row.slice(0, slash).normalize("NFC");
    if (directory !== previousDirectory) { previousDirectory = directory; include(known, directory); }
    const at = ("/" + row).indexOf(marker);
    if (at < 0) continue;
    const owner = row.slice(0, Math.max(0, at - 1)).normalize("NFC");
    if (owner !== previousOwner) { previousOwner = owner; include(candidates, owner); }
  }
  return { known, candidates };
}

/** 📂️ Decodes the closed owner-authored source table without importing an external TOML runtime. */
export function parseRegistrySourceRoots(source: string): readonly string[] {
  const table = "package.metadata.semio.sources";
  const headers = source.match(/^\[package\.metadata\.semio\.sources\]\s*$/gmu) ?? [];
  if (headers.length > 1) throw new Error("Duplicate registry source table");
  const body = tomlTableBody(source, table);
  if (body === undefined) return [];
  const rows = body.split("\n").map((line) => line.trim()).filter((line) => line && !line.startsWith("#"));
  if (rows.length !== 1 || !/^artifacts\s*=\s*\[.*\]$/u.test(rows[0]!)) throw new Error("Registry sources require one closed artifacts list");
  let paths: unknown;
  try { paths = JSON.parse(rows[0]!.slice(rows[0]!.indexOf("=" ) + 1).trim()); } catch { throw new Error("Registry source list requires canonical quoted TOML paths"); }
  if (!Array.isArray(paths) || paths.length > 64 || new Set(paths).size !== paths.length || paths.some((path) => typeof path !== "string" || !path || path.length > 4096 || /^(?:[/\\]|[A-Za-z]:)/u.test(path) || /[\\\u0000-\u001f]/u.test(path) || path.split("/").some((part: string) => !part || part === "."))) throw new Error("Invalid registry artifact source roots");
  return paths as string[];
}

export interface RegistryCompilerImport {
  readonly path: string;
  readonly kind: string;
}

export type RegistryCompilerLanguage = "ts" | "tsx" | "js" | "jsx";

/** 🔎️ Validates Bun's runtime compiler capability and returns owned import records. */
export function scanRegistryCompilerImports(source: string, language: RegistryCompilerLanguage, platform: unknown = undefined): readonly RegistryCompilerImport[] {
  if (language !== "ts" && language !== "tsx" && language !== "js" && language !== "jsx") throw new Error("Registry import discovery requires an explicit supported compiler language.");
  if (platform === undefined) return new TranspilerV1({ loader: language }).scanImports(source).map((row) => ({ path: row.path, kind: row.kind }));
  if (platform === null || typeof platform !== "object" && typeof platform !== "function") throw new Error("Registry import discovery requires Bun's compiler runtime.");
  const constructor: unknown = Reflect.get(platform, "Transpiler");
  if (typeof constructor !== "function") throw new Error("Registry import discovery requires Bun.Transpiler.");
  const compiler: unknown = Reflect.construct(constructor, [{ loader: language }]);
  if (compiler === null || typeof compiler !== "object") throw new Error("Bun.Transpiler returned an invalid compiler.");
  const scan: unknown = Reflect.get(compiler, "scanImports");
  if (typeof scan !== "function") throw new Error("Bun.Transpiler does not expose scanImports.");
  const imports: unknown = Reflect.apply(scan, compiler, [source]);
  if (!Array.isArray(imports)) throw new Error("Bun.Transpiler returned invalid import records.");
  return imports.map((entry: unknown) => {
    if (entry === null || typeof entry !== "object") throw new Error("Bun.Transpiler returned an invalid import record.");
    const path: unknown = Reflect.get(entry, "path"), kind: unknown = Reflect.get(entry, "kind");
    if (typeof path !== "string" || typeof kind !== "string") throw new Error("Bun.Transpiler import records require string path and kind.");
    return { path, kind };
  });
}

/** 🔗️ Scans the physical leaf's language without fallback, preserving Unicode source specifiers. */
export function registryStaticImports(source: string, sourcePath: string): readonly string[] {
  const extension = extname(sourcePath);
  const language: RegistryCompilerLanguage | undefined = extension === ".ts" || extension === ".mts" || extension === ".cts" ? "ts" : extension === ".tsx" ? "tsx" : extension === ".js" || extension === ".mjs" || extension === ".cjs" ? "js" : extension === ".jsx" ? "jsx" : undefined;
  if (!language) throw new Error(`Registry implementation language is not supported: ${sourcePath}`);
  let imports: readonly RegistryCompilerImport[];
  try { imports = scanRegistryCompilerImports(source.replace(/^#![^\n]*(?:\n|$)/u, "\n"), language); }
  catch (error) { throw new Error(`Registry compiler import scan failed for ${sourcePath}: ${error instanceof Error ? error.message : String(error)}`); }
  return [...new Set(imports.filter((entry) => entry.kind === "import-statement").map((entry) => {
    const decoded = Buffer.from(entry.path, "latin1").toString("utf8");
    return decoded !== entry.path && !decoded.includes("\ufffd") && source.includes(decoded) ? decoded : entry.path;
  }))].sort();
}

export type RegistryCompilerInputRole = "implementation-entry" | "static-import";

/** 🎭️ Admits a caller-supplied role string, so the boundary check is expressible and the roles stay closed. */
function isRegistryCompilerInputRole(value: string): value is RegistryCompilerInputRole {
  return value === "implementation-entry" || value === "static-import";
}

export interface RegistryCompilerInputDependencies {
  readonly kind: "module" | "json-data";
  readonly imports: readonly string[];
}

/** 🧾️ Admits strict JSON only as imported data; compiler entries retain their exact module grammar. */
export function registryCompilerInputDependencies(source: string, sourcePath: string, role: string): RegistryCompilerInputDependencies {
  if (!isRegistryCompilerInputRole(role)) throw new Error(`Registry compiler input role is not supported: ${role}`);
  if (role === "static-import" && extname(sourcePath) === ".json") {
    try { JSON.parse(source); }
    catch (error) { throw new Error(`Registry imported JSON is invalid: ${sourcePath}: ${error instanceof Error ? error.message : String(error)}`); }
    return { kind: "json-data", imports: [] };
  }
  return { kind: "module", imports: registryStaticImports(source, sourcePath) };
}
