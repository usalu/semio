/** 📇️ The schema-document index shards the mutation derive reads: per plugin or module directory, which production schema document answers each `$id`. */

import { compileJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { readFileSync, readdirSync, type Dirent } from "node:fs";
import { join, relative, sep } from "node:path";

const SCHEMA_INDEX_SCHEMA = "semio.dsl.mutation-schema-document-index-shard/v1";
/** 🗂️ Workspace-relative directory of the shards; the derive reads the same locator (`MUTATION_SCHEMA_INDEX_DIRECTORY`). */
export const SCHEMA_INDEX_DIRECTORY = "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index";
const SCHEMA_INDEX_EXCLUDED = new Set(["target", "node_modules", "dist", "🗑️generated", "📦️packages"]);
const SCHEMA_INDEX_COLLECTIONS = new Set(["🧫️fixtures", "🧪️fixtures", "🧫️examples", "🧪️examples", "🧪️tests"]);

/** 🙈️ Literal bare names and root-anchored directory paths from the workspace ignore list. */
export function schemaIndexIgnoredNamesV1(repoRoot: string): ReadonlySet<string> {
  try {
    return new Set(readFileSync(join(repoRoot, ".gitignore"), "utf8").split(/\r?\n/u).map((line) => line.trim().normalize("NFC")).filter((line) => line.length > 0 && !/^[#!]|[*?[\\]/u.test(line) && (!line.includes("/") || /^\/(?:[^/]+\/)+$/u.test(line))));
  } catch {
    return new Set();
  }
}

/** 🚫️ Match a bare directory name or an exact workspace-rooted directory path. */
function schemaIndexIgnored(ignored: ReadonlySet<string>, name: string, segments: readonly string[]): boolean {
  return ignored.has(name) || ignored.has(`/${segments.join("/")}/`);
}

/** 🧫️ An example collection keeps its name when that directory is itself a module. */
function schemaIndexExampleCollection(segments: readonly string[]): boolean {
  return segments.some((part, index) => SCHEMA_INDEX_COLLECTIONS.has(part) && segments[index - 1] !== "🔨️modules");
}

/** 🗂️ Directory entries in UTF-8 order, the order that makes a duplicate `$id` pick one path on every platform. */
function schemaIndexEntries(directory: string): Dirent[] {
  try {
    return readdirSync(directory, { withFileTypes: true }).sort((left, right) => Buffer.compare(Buffer.from(left.name), Buffer.from(right.name)));
  } catch {
    return [];
  }
}

/** 🧭️ Workspace-relative path with forward slashes. */
function schemaIndexRelative(repoRoot: string, path: string): string {
  const relativePath = relative(repoRoot, path);
  if (relativePath.startsWith("..") || relativePath === "") throw new Error(`schema index path escapes the workspace: ${path}`);
  return relativePath.split(sep).join("/").normalize("NFC");
}

/** 🗂️ `$id` to absolute path for the production schema documents under `root`, excluding example collections before they are read. */
export function schemaDocumentIndex(root: string, ignored: ReadonlySet<string> = new Set(), repoRoot: string = root): Map<string, string> {
  const segments = root.split(sep).filter((part) => part.length > 0);
  const index = new Map<string, string>();
  if (schemaIndexExampleCollection(segments)) return index;
  const walk = (directory: string, directorySegments: readonly string[], schema: boolean): void => {
    for (const entry of schemaIndexEntries(directory)) {
      if (entry.isSymbolicLink()) continue;
      const name = entry.name.normalize("NFC");
      const next = [...directorySegments, name];
      const path = join(directory, entry.name);
      if (entry.isDirectory()) {
        if (name.startsWith(".") || SCHEMA_INDEX_EXCLUDED.has(name) || schemaIndexIgnored(ignored, name, schemaIndexRelative(repoRoot, path).split("/")) || schemaIndexExampleCollection(next)) continue;
        walk(path, next, schema || name === "🧬️schema");
      } else if (schema && entry.isFile() && name.endsWith(".json")) {
        let id: unknown;
        try { id = JSON.parse(readFileSync(path, "utf8")).$id; } catch { id = undefined; }
        if (typeof id !== "string" || id.length === 0) continue;
        if (!index.has(id)) index.set(id, path);
      }
    }
  };
  walk(root, segments, segments.includes("🧬️schema"));
  return index;
}

/** 🧭️ The search root the derive selects for a schema directory: its plugin, else its module, else the directory that owns the schema. */
function schemaSearchRoot(schemaDirectory: string): string | undefined {
  const segments = schemaDirectory.split("/");
  const under = (parent: string): string | undefined => {
    const index = segments.findLastIndex((segment, position) => position > 0 && segments[position - 1] === parent && segment.length > 0);
    return index >= 0 ? segments.slice(0, index + 1).join("/") : undefined;
  };
  const owner = segments.slice(0, -1).join("/");
  return under("🔌️plugins") ?? under("🔨️modules") ?? (owner.length > 0 ? owner : undefined);
}

/** 🧭️ Every plugin and module directory a leaf can select as its search root. */
function schemaIndexRoots(repoRoot: string, ignored: ReadonlySet<string>): string[] {
  const roots: string[] = [];
  const walk = (directory: string, segments: readonly string[]): void => {
    for (const entry of schemaIndexEntries(directory)) {
      if (!entry.isDirectory() || entry.isSymbolicLink()) continue;
      const name = entry.name.normalize("NFC");
      const next = [...segments, name];
      if (name.startsWith(".") || SCHEMA_INDEX_EXCLUDED.has(name) || schemaIndexIgnored(ignored, name, next) || schemaIndexExampleCollection(next)) continue;
      const path = join(directory, entry.name);
      if (name === "🔌️plugins" || name === "🔨️modules") {
        for (const child of schemaIndexEntries(path)) {
          if (!child.isDirectory() || child.isSymbolicLink()) continue;
          const childName = child.name.normalize("NFC");
          const childSegments = [...next, childName];
          if (childName.startsWith(".") || SCHEMA_INDEX_EXCLUDED.has(childName) || schemaIndexIgnored(ignored, childName, childSegments) || schemaIndexExampleCollection(childSegments)) continue;
          roots.push(childSegments.join("/"));
        }
      }
      if (name === "🧬️schema" && schemaIndexEntries(path).some((child) => child.isDirectory() && !child.isSymbolicLink() && child.name.normalize("NFC") === "🧬️mutations")) {
        const owner = schemaSearchRoot(next.join("/"));
        if (owner !== undefined && !schemaIndexExampleCollection(owner.split("/"))) roots.push(owner);
      }
      walk(path, next);
    }
  };
  walk(repoRoot, []);
  return [...new Set(roots)].sort();
}

/** 🧬️ One generated shard: the `$id` documents of one search root, the only index file a derive of that root reads and tracks. */
export interface SchemaIndexShardV1 { readonly root: string; readonly path: string; readonly text: string }

/** 🗂️ Workspace-relative path of the shard of `root`, mirroring the root under the shard directory. */
export function schemaIndexShardPathV1(root: string): string {
  return `${SCHEMA_INDEX_DIRECTORY}/${root}.json`;
}

/** 🧬️ The shards of every search root that holds documents, in root order, each validated against `MutationSchemaDocumentIndexShardV1`; the bytes of a shard depend on its own root's documents alone. */
export function mutationSchemaDocumentIndexShardsProjection(repoRoot: string): SchemaIndexShardV1[] {
  const ignored = schemaIndexIgnoredNamesV1(repoRoot);
  const document = JSON.parse(readFileSync(join(import.meta.dirname, "../🧬️schema/🔣️.json"), "utf8"));
  const validator = compileJsonSchemaSubset(document.$defs.MutationSchemaDocumentIndexShardV1, document);
  const shards: SchemaIndexShardV1[] = [];
  for (const root of schemaIndexRoots(repoRoot, ignored)) {
    const documents: Record<string, string> = {};
    for (const [id, path] of [...schemaDocumentIndex(join(repoRoot, root), ignored, repoRoot)].sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0)) documents[id] = schemaIndexRelative(repoRoot, path);
    if (Object.keys(documents).length === 0) continue;
    const projection = { schema: SCHEMA_INDEX_SCHEMA, root, documents };
    const validation = validator.validate(projection);
    if (validation.length) throw new Error(`schema document index shard ${root} is outside its schema: ${validation.join("; ")}`);
    if (Object.values(documents).some((path) => !path.startsWith(`${root}/`))) throw new Error(`schema document index shard ${root} references a path outside its root`);
    shards.push({ root, path: schemaIndexShardPathV1(root), text: `${JSON.stringify(projection, null, 2)}\n` });
  }
  return shards;
}

/** 🧹️ Workspace-relative paths of the shard files on disk, sorted. */
export function schemaIndexShardFilesV1(repoRoot: string): string[] {
  const files: string[] = [];
  const walk = (directory: string): void => {
    for (const entry of schemaIndexEntries(join(repoRoot, directory))) {
      const path = `${directory}/${entry.name.normalize("NFC")}`;
      if (entry.isSymbolicLink()) continue;
      if (entry.isDirectory()) walk(path);
      else if (entry.isFile()) files.push(path);
    }
  };
  walk(SCHEMA_INDEX_DIRECTORY);
  return files.sort();
}

/** 🧭️ What the shard directory must become: every shard to write and every present file no shard owns. */
export function schemaIndexShardPlanV1(repoRoot: string): { readonly shards: SchemaIndexShardV1[]; readonly staleRemovals: string[] } {
  const shards = mutationSchemaDocumentIndexShardsProjection(repoRoot);
  const expected = new Set(shards.map((shard) => shard.path));
  return { shards, staleRemovals: schemaIndexShardFilesV1(repoRoot).filter((path) => !expected.has(path)) };
}
