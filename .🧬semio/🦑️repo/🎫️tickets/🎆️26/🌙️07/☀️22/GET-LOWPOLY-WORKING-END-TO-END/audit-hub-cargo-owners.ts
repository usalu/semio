/** 🔍️ Audits inherited Cargo dependencies against the declared hub workspace owners. */
import { join } from "node:path";

const root = Bun.argv[2] ?? "🌎️hub";
const apply = Bun.argv.includes("--apply");
type Dependency = { workspace?: boolean; path?: string };
type DependencyGroups = Record<string, Dependency>;
type CargoGroups = { dependencies?: DependencyGroups; "dev-dependencies"?: DependencyGroups; "build-dependencies"?: DependencyGroups };
type Manifest = CargoGroups & {
  package?: { name?: string };
  workspace?: { members: string[]; dependencies: DependencyGroups };
  target?: Record<string, CargoGroups>;
};
const path = join(root, "Cargo.toml");
const source = await Bun.file(path).text();
const workspace = (Bun.TOML.parse(source) as Manifest).workspace;
if (!workspace || workspace.members.some(member => /[*?]/u.test(member))) throw new Error("Expected explicit Cargo members");
const owner = new Map<string, string>();
const missing = new Map<string, string[]>();
const absent: string[] = [];
const groups = (manifest: CargoGroups) => [manifest.dependencies, manifest["dev-dependencies"], manifest["build-dependencies"]];
for (const member of workspace.members) {
  const declaration = Bun.file(join(root, member, "Cargo.toml"));
  if (!await declaration.exists()) { absent.push(member); continue; }
  const spec = Bun.TOML.parse(await declaration.text()) as Manifest;
  const name = spec.package?.name;
  if (name) {
    if (owner.has(name)) throw new Error("Hub package has more than one explicit owner: " + name);
    owner.set(name, member);
  }
  for (const dependencies of groups(spec).concat(Object.values(spec.target ?? {}).flatMap(groups))) {
    for (const [dep, definition] of Object.entries(dependencies ?? {})) {
      if (definition.workspace !== true || dep in workspace.dependencies) continue;
      const consumers = missing.get(dep) ?? [];
      if (!consumers.includes(member)) consumers.push(member);
      missing.set(dep, consumers);
    }
  }
}
const gaps = [...missing].map(([dependency, consumers]) => ({ dependency, consumers, owner: owner.get(dependency) ?? null }));
console.log(JSON.stringify({ members: workspace.members.length, absent, gaps }, null, 2));
if (!apply || !gaps.length) process.exit(0);
if (absent.length || gaps.some(gap => gap.owner === null)) throw new Error("Resolve package provenance before updating the workspace");
const header = "[workspace.dependencies]\n";
if (!source.includes(header)) throw new Error("Hub dependency layout changed");
const entries = gaps.map(gap => gap.dependency + " = { path = " + JSON.stringify(gap.owner) + " }").join("\n");
const updated = source.replace(header, header + entries + "\n");
const resolved = (Bun.TOML.parse(updated) as Manifest).workspace!;
for (const gap of gaps) if (resolved.dependencies[gap.dependency]?.path !== gap.owner) throw new Error("Invalid generated ownership entry");
const temporary = join(import.meta.dir, "🗑️generated", "hub-cargo-next.toml");
const fs = await import("node:fs/promises");
await fs.writeFile(temporary, updated, { flag: "wx" });
if (await Bun.file(path).text() !== source) throw new Error("The shared hub manifest changed during verification");
await fs.rename(temporary, path);
