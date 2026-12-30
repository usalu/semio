import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

type Dependency = string | { workspace?: boolean; path?: string };
type DependencyTables = {
  dependencies?: Record<string, Dependency>;
  "build-dependencies"?: Record<string, Dependency>;
  "dev-dependencies"?: Record<string, Dependency>;
};
type Manifest = DependencyTables & {
  package?: { workspace?: string };
  workspace?: { dependencies?: Record<string, Dependency> };
  target?: Record<string, DependencyTables>;
};

const checkout = process.cwd();
const parsed = new Map<string, Manifest>();
const read = (file: string): Manifest => {
  const cached = parsed.get(file);
  if (cached) return cached;
  const manifest = Bun.TOML.parse(readFileSync(file, "utf8")) as Manifest;
  parsed.set(file, manifest);
  return manifest;
};

const workspaceOf = (file: string, manifest: Manifest): string | undefined => {
  if (manifest.workspace) return file;
  if (manifest.package?.workspace) return resolve(dirname(file), manifest.package.workspace, "Cargo.toml");
  let directory = dirname(dirname(file));
  while (directory !== dirname(directory)) {
    const candidate = join(directory, "Cargo.toml");
    if (existsSync(candidate) && read(candidate).workspace) return candidate;
    directory = dirname(directory);
  }
  return undefined;
};

const work = process.argv.slice(3).map(file => resolve(checkout, file));
const visited = new Set<string>();
const failures: { owner: string; workspace?: string; dependency: string; problem: string }[] = [];
const local = (file: string): string => relative(checkout, file).split(/[\\/]/u).join("/");
for (const file of work) {
  if (visited.has(file)) continue;
  visited.add(file);
  const manifest = read(file);
  const workspace = workspaceOf(file, manifest);
  const tables = [manifest, ...Object.values(manifest.target ?? {})];
  for (const table of tables) {
    for (const dependencies of [table.dependencies, table["build-dependencies"], table["dev-dependencies"]]) {
      for (const [dependency, defined] of Object.entries(dependencies ?? {})) {
        if (typeof defined === "string") continue;
        const origin = defined.workspace ? workspace : file;
        const spec = defined.workspace && workspace ? read(workspace).workspace?.dependencies?.[dependency] : defined;
        if (!spec || !origin) {
          failures.push({ owner: local(file), workspace: workspace && local(workspace), dependency, problem: "Missing inherited dependency" });
          continue;
        }
        if (typeof spec === "string" || !spec.path) continue;
        const target = resolve(dirname(origin), spec.path, "Cargo.toml");
        if (existsSync(target)) work.push(target);
        else failures.push({ owner: local(file), workspace: workspace && local(workspace), dependency, problem: "Path manifest absent: " + local(target) });
      }
    }
  }
}

writeFileSync(process.argv[2]!, JSON.stringify({ crates: visited.size, failures }, null, 2) + "\n");
console.log({ crates: visited.size, failures: failures.length, first: failures.slice(0, 8) });
if (failures.length) process.exitCode = 1;
