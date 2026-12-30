import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const output = process.argv[3];
const componentPath = "🧩️component/📦️packages/🦀️rust/Cargo.toml";
const app = "🌎️hub/🧩️compositions/🪵️sourcing";
const extensions = "✏️s/🔌️plugins/🪵️sourcing/🧩️extensions";
const roster = [join(app, "📦️packages/🦀️rust/Cargo.toml"), ...readdirSync(resolve(root, extensions), { withFileTypes: true })
  .filter(entry => entry.isDirectory())
  .map(entry => join(extensions, entry.name, componentPath))
  .filter(path => existsSync(resolve(root, path)))];
if (roster.length !== 13) throw Error(`Expected the app and 12 catalogue component manifests, found ${roster.length}`);

const manifests = new Map();
const workspaces = new Map();
const queue = roster.map(path => resolve(root, path));
const visited = new Set();
const issues = [];

function parse(path) {
  if (!manifests.has(path)) manifests.set(path, Bun.TOML.parse(readFileSync(path, "utf8")));
  return manifests.get(path);
}

function owner(manifest, value) {
  if (workspaces.has(manifest)) return workspaces.get(manifest);
  const explicit = value.package?.workspace;
  if (typeof explicit === "string") {
    const path = resolve(dirname(manifest), explicit, "Cargo.toml");
    if (!existsSync(path) || !parse(path).workspace) throw Error(`Cargo workspace unavailable at ${relative(root, path)}`);
    workspaces.set(manifest, path);
    return path;
  }
  for (let directory = dirname(manifest); ; directory = dirname(directory)) {
    const path = join(directory, "Cargo.toml");
    if (existsSync(path) && parse(path).workspace) {
      workspaces.set(manifest, path);
      return path;
    }
    if (directory === root || directory === dirname(directory)) return undefined;
  }
}

function sections(value) {
  return [value, ...Object.values(value.target ?? {})].flatMap(section =>
    ["dependencies", "build-dependencies", "dev-dependencies"].map(kind => [kind, section[kind] ?? {}])
  );
}

for (let index = 0; index < queue.length; index += 1) {
  if (index >= 50000 || visited.size >= 4096) throw Error("Cargo path dependency inspection exceeded its bound");
  const path = queue[index];
  if (visited.has(path)) continue;
  visited.add(path);
  const name = relative(root, path);
  try {
    const data = parse(path);
    for (const [section, dependencies] of sections(data)) for (const [key, declared] of Object.entries(dependencies)) {
      if (typeof declared !== "object" || declared === null) continue;
      const workspace = declared.workspace === true ? owner(path, data) : undefined;
      const dependency = declared.workspace === true ? (workspace && parse(workspace).workspace.dependencies?.[key]) : declared;
      if (dependency === undefined) {
        issues.push({ manifest: name, section, dependency: key, problem: "Missing inherited dependency", workspace: workspace ? relative(root, workspace) : null });
        continue;
      }
      if (typeof dependency.path !== "string") continue;
      const referred = resolve(dirname(workspace ?? path), dependency.path, "Cargo.toml");
      if (!existsSync(referred)) {
        issues.push({ manifest: name, section, dependency: key, problem: "Missing dependency manifest", target: relative(root, referred) });
        continue;
      }
      const target = parse(referred).package?.name;
      if (target !== (dependency.package ?? key)) {
        issues.push({ manifest: name, section, dependency: key, problem: "Manifest name differs from dependency", expected: dependency.package ?? key, actual: target, target: relative(root, referred) });
      }
      if (!visited.has(referred)) queue.push(referred);
    }
  } catch (error) {
    issues.push({ manifest: name, problem: String(error) });
  }
}
const report = { selectedComponents: roster.length, checkedPathManifests: visited.size, issues };
if (output) writeFileSync(output, JSON.stringify(report, null, 2) + "\n");
console.log(JSON.stringify({ ...report, issueCount: issues.length, issues: issues.slice(0, 12) }, null, 2));
process.exitCode = Number(issues.length > 0);
