/** 🔗️ Checks requested Cargo features against path dependency owners in Hub, plugins and the framework. */
import { dirname, join, resolve } from "node:path";

type Dependency = { path?: string; workspace?: boolean; optional?: boolean; features?: string[] };
type Scope = Record<"dependencies" | "dev-dependencies" | "build-dependencies", Record<string, Dependency | string>>;
type Manifest = Partial<Scope> & {
  package?: { name?: string; workspace?: string };
  workspace?: Partial<Scope>;
  features?: Record<string, string[]>;
  target?: Record<string, Partial<Scope>>;
};

const areas = ["🌎️hub", "✏️s", "🧰️framework"];
const sections = ["dependencies", "dev-dependencies", "build-dependencies"] as const;
const skip = new Set([".cache", ".git", "node_modules", "target"]);
const parsed = new Map<string, Manifest | null>();
const issues = new Set<string>();
let checked = 0;

async function read(path: string): Promise<Manifest | null> {
  const full = resolve(path);
  if (!parsed.has(full)) {
    const file = Bun.file(full);
    let value = null;
    if (await file.exists()) value = Bun.TOML.parse(await file.text()) as Manifest;
    parsed.set(full, value);
  }
  return parsed.get(full)!;
}

function available(owner: Manifest, feature: string): boolean {
  if (Object.hasOwn(owner.features ?? {}, feature)) return true;
  if (Object.values(owner.features ?? {}).some(group => group.includes("dep:" + feature))) return false;
  return [owner, ...Object.values(owner.target ?? {})].some(scope => {
    const dependency = scope.dependencies?.[feature] ?? scope["build-dependencies"]?.[feature];
    return typeof dependency === "object" && dependency.optional === true;
  });
}

for (const area of areas) for (const relative of new Bun.Glob("**/Cargo.toml").scanSync({ cwd: area, onlyFiles: true })) {
  if (relative.split("/").some(part => skip.has(part))) continue;
  const path = join(area, relative);
  const manifest = await read(path);
  if (!manifest) continue;
  const base = dirname(path);
  const workspace = manifest.package?.workspace === undefined ? null : resolve(base, manifest.package.workspace, "Cargo.toml");
  const inherited = workspace ? (await read(workspace))?.workspace?.dependencies : undefined;
  const dependencies = new Map<string, { path: string; features: string[] }>();
  for (const scope of [manifest, ...Object.values(manifest.target ?? {})]) for (const section of sections) {
    for (const [alias, declaration] of Object.entries(scope[section] ?? {})) {
      if (typeof declaration !== "object") continue;
      const defaultDependency = declaration.workspace ? inherited?.[alias] : undefined;
      const definition = typeof defaultDependency === "object" ? defaultDependency : declaration;
      if (!definition.path) continue;
      const target = resolve(declaration.workspace && workspace ? dirname(workspace) : base, definition.path, "Cargo.toml");
      const required = new Set([...(definition.features ?? []), ...(declaration.features ?? [])]);
      for (const group of Object.values(manifest.features ?? {})) for (const value of group) {
        const [dep, feature] = value.split("/", 2);
        if (feature && dep?.replace(/\?$/u, "") === alias) required.add(feature);
      }
      if (!required.size) continue;
      const key = alias + "\n" + target;
      const existing = dependencies.get(key);
      if (existing) existing.features.push(...required);
      else dependencies.set(key, { path: target, features: [...required] });
    }
  }
  for (const dependency of dependencies.values()) {
    const owner = await read(dependency.path);
    for (const feature of new Set(dependency.features)) {
      checked++;
      if (!owner || !available(owner, feature)) issues.add([path, owner?.package?.name ?? dependency.path, feature].join(" | "));
    }
  }
}

console.log(`Checked ${checked} local feature requests, found ${issues.size} unresolved`);
for (const issue of issues) console.log(issue);
if (issues.size) process.exitCode = 1;
