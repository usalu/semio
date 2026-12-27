import { readFile, stat } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const requested = ["Cargo.toml", "🧰️framework/Cargo.toml", "🌎️hub/Cargo.toml"].map(name => join(root, name));
const pending = new Map(requested.map(path => [path, new Set(["workspace"])]));
const observed = new Set<string>();
const manifests = new Map<string, Manifest>();
const missing = new Map<string, Set<string>>();

type Manifest = {
  package?: { workspace?: string };
  workspace?: { members?: string[]; dependencies?: Table };
  target?: Record<string, Table>;
} & Table;
type Table = Record<string, unknown>;

/** 🔗️ Finds the local path dependencies declared in a Cargo dependency table. */
function paths(table: Table | undefined): string[] {
  return Object.values(table ?? {}).flatMap(value => {
    if (typeof value !== "object" || value === null || !("path" in value) || typeof value.path !== "string") return [];
    return [value.path];
  });
}

/** 📍️ Records a path dependency with the manifest that names it. */
function add(path: string, origin: string): void {
  if (missing.has(path)) missing.get(path)!.add(origin);
  if (observed.has(path)) return;
  if (!pending.has(path)) pending.set(path, new Set());
  pending.get(path)!.add(origin);
}

while (pending.size) {
  const part = [...pending.entries()].slice(0, 64);
  for (const [path] of part) {
    pending.delete(path);
    observed.add(path);
  }
  await Promise.all(part.map(async ([path, origins]) => {
    if (!(await stat(path).catch(() => undefined))?.isFile()) {
      missing.set(path, origins);
      return;
    }
    const manifest = Bun.TOML.parse(await readFile(path, "utf8")) as Manifest;
    manifests.set(path, manifest);
    const directory = dirname(path);
    if (manifest.package?.workspace !== undefined) add(resolve(directory, manifest.package.workspace, "Cargo.toml"), path);
    for (const member of manifest.workspace?.members ?? []) {
      const members = /[*?\[]/u.test(member) ? [...new Bun.Glob(member).scanSync({cwd:directory, onlyFiles:false})] : [member];
      for (const name of members) add(join(directory, name, "Cargo.toml"), path);
    }
    for (const table of [manifest, ...Object.values(manifest.target ?? {})]) {
      for (const kind of ["dependencies", "dev-dependencies", "build-dependencies"]) {
        for (const dependency of paths(table[kind] as Table)) add(resolve(directory, dependency, "Cargo.toml"), path);
      }
    }
    for (const dependency of paths(manifest.workspace?.dependencies)) add(resolve(directory, dependency, "Cargo.toml"), path);
  }));
}

const missingWorkspaceDependencies: { manifest: string; workspace: string; dependency: string }[] = [];
for (const [file, manifest] of manifests) {
  let owner = manifest.workspace ? file : undefined;
  if (manifest.package?.workspace !== undefined) owner = resolve(dirname(file), manifest.package.workspace, "Cargo.toml");
  if (owner === undefined) {
    for (let parent = dirname(dirname(file)); parent !== dirname(parent); parent = dirname(parent)) {
      const candidate = join(parent, "Cargo.toml");
      if (manifests.get(candidate)?.workspace !== undefined) {
        owner = candidate;
        break;
      }
    }
  }
  if (owner === undefined) continue;
  const dependencies = manifests.get(owner)?.workspace?.dependencies ?? {};
  for (const table of [manifest, ...Object.values(manifest.target ?? {})]) {
    for (const kind of ["dependencies", "dev-dependencies", "build-dependencies"]) {
      for (const [name, value] of Object.entries((table[kind] as Table) ?? {})) {
        if (typeof value !== "object" || value === null || !("workspace" in value) || value.workspace !== true) continue;
        if (!(name in dependencies)) missingWorkspaceDependencies.push({ manifest:relative(root,file), workspace:relative(root,owner), dependency:name });
      }
    }
  }
}

console.log(JSON.stringify({
  checked: observed.size,
  missingWorkspaceDependencies,
  missing: [...missing].map(([path, origins]) => ({path:relative(root,path), from:[...origins].map(origin=>relative(root,origin))})),
}, null, 2));
process.exitCode = missing.size > 0 || missingWorkspaceDependencies.length > 0 ? 1 : 0;
