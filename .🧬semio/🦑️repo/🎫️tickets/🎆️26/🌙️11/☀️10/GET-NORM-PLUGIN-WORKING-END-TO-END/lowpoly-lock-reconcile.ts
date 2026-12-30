import { readFileSync, writeFileSync, statSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly";
const any = join(root, "🏅️standards/🔖️1/🪆️subsets/✳️any");
const workspace = Bun.TOML.parse(readFileSync(join(root, "Cargo.toml"), "utf8")) as any;
const memberPaths = [
  "✏️editor/🎮️commands/🧬️dispatch",
  "✏️editor/🎮️commands/📤️media",
  "✏️editor/🎮️commands/🖌️paint",
  "🧬️schema/🧬️mutations/👥️groups",
  "🧬️schema/🧬️mutations/🖌️paint-content",
];
const members = memberPaths.map(path => Bun.TOML.parse(readFileSync(join(any, path, "📦️packages/🦀️rust/Cargo.toml"), "utf8")) as any);
const edges: Record<string, string[]> = {
  "semio-s-artifact-lowpoly-lowpoly-commands": ["semio-s-artifact-lowpoly-lowpoly-commands-media", "semio-s-artifact-lowpoly-lowpoly-commands-paint"],
  "semio-s-artifact-lowpoly-lowpoly-editor": ["semio-s-artifact-lowpoly-lowpoly-commands-dispatch"],
  "semio-s-artifact-lowpoly-lowpoly-mut-objects": ["semio-s-artifact-lowpoly-lowpoly-mut-groups"],
  "semio-s-artifact-lowpoly-lowpoly-mut-paint": ["semio-s-artifact-lowpoly-lowpoly-mut-paint-content"],
};
const locks = [join(root, "Cargo.lock"), "🌎️hub/Cargo.lock"];
const snapshots = locks.map(path => ({ path, text: readFileSync(path, "utf8"), stat: statSync(path) }));
const expectedNames = new Set(members.map(row => row.package.name));
if (expectedNames.size !== 5) throw Error("new package identities are not unique");

function manifestDependencies(manifest: any, includeDev: boolean): string[] {
  const sections = [manifest.dependencies ?? {}, ...(includeDev ? [manifest["dev-dependencies"] ?? {}] : [])];
  const names = new Set<string>();
  for (const section of sections) for (const [key, value] of Object.entries(section) as [string, any][]) {
    const workspaceEntry = workspace.workspace.dependencies[key];
    const packageName = typeof value === "object" && value?.package ? value.package : workspaceEntry?.package ?? key;
    names.add(packageName);
  }
  return [...names].sort();
}
function insertDependencies(section: string, additions: string[]): string {
  return section.replace(/^dependencies = \[\n([\s\S]*?)^\]/m, (_match, body: string) => {
    const lines = body.split("\n").filter(Boolean);
    for (const name of additions) {
      const line = ` "${name}",`;
      if (lines.includes(line)) continue;
      let index = lines.findIndex(existing => existing > line);
      if (index < 0) index = lines.length;
      lines.splice(index, 0, line);
    }
    return `dependencies = [\n${lines.join("\n")}\n]`;
  });
}
function externalRows(doc: any): string[] {
  return doc.package.filter((row: any) => row.source).map((row: any) => JSON.stringify([row.name, row.version, row.source, row.checksum ?? null]));
}
function update(snapshot: typeof snapshots[number]): string {
  const before = Bun.TOML.parse(snapshot.text) as any;
  const local = snapshot.path !== "🌎️hub/Cargo.lock";
  const sections = snapshot.text.split(/(?=^\[\[package\]\]\s*$)/m);
  const header = sections.shift()!;
  const parsed = sections.map(section => ({ section, row: (Bun.TOML.parse(section) as any).package[0] }));
  for (const name of expectedNames) if (parsed.some(item => item.row.name === name)) throw Error(`${snapshot.path}: ${name} already exists; inspect concurrent change`);
  const newRows = members.map(manifest => ({ name: manifest.package.name as string, version: workspace.workspace.package.version as string, dependencies: manifestDependencies(manifest, local) }));
  for (const row of newRows) for (const dependency of row.dependencies) {
    const matches = before.package.filter((existing: any) => existing.name === dependency);
    if (matches.length !== 1 && !expectedNames.has(dependency)) throw Error(`${snapshot.path}: dependency ${dependency} has ${matches.length} existing lock identities`);
  }
  for (const [name, additions] of Object.entries(edges)) {
    const matches = parsed.filter(item => item.row.name === name);
    if (matches.length !== 1) throw Error(`${snapshot.path}: expected one ${name}`);
    const item = matches[0];
    const updated = insertDependencies(item.section, additions);
    if (updated === item.section && additions.some(dep => !item.row.dependencies?.includes(dep))) throw Error(`${snapshot.path}: cannot add edges to ${name}`);
    item.section = updated;
  }
  for (const row of newRows) {
    const section = `[[package]]\nname = "${row.name}"\nversion = "${row.version}"\ndependencies = [\n${row.dependencies.map(name => ` "${name}",\n`).join("")}]\n\n`;
    let index = parsed.findIndex(item => item.row.name > row.name);
    if (index < 0) index = parsed.length;
    parsed.splice(index, 0, { section, row });
  }
  const output = header + parsed.map(item => item.section).join("");
  const after = Bun.TOML.parse(output) as any;
  const expected = structuredClone(before);
  for (const [name, additions] of Object.entries(edges)) {
    const row = expected.package.find((item: any) => item.name === name);
    row.dependencies = [...new Set([...(row.dependencies ?? []), ...additions])].sort();
  }
  for (const row of newRows) {
    let index = expected.package.findIndex((item: any) => item.name > row.name);
    if (index < 0) index = expected.package.length;
    expected.package.splice(index, 0, row);
  }
  if (!isDeepStrictEqual(after, expected)) throw Error(`${snapshot.path}: structural difference beyond the explicit package rows and edges`);
  if (!isDeepStrictEqual(externalRows(before), externalRows(after))) throw Error(`${snapshot.path}: external package tuple changed`);
  console.log(`${snapshot.path}: ${newRows.length} local package rows; ${Object.values(edges).flat().length} local edges; ${externalRows(before).length} external tuples unchanged`);
  return output;
}
const outputs = snapshots.map(update);
if (process.argv.includes("--apply")) {
  for (const snapshot of snapshots) {
    const current = statSync(snapshot.path);
    if (current.mtimeMs !== snapshot.stat.mtimeMs || readFileSync(snapshot.path, "utf8") !== snapshot.text) throw Error(`${snapshot.path}: changed concurrently; nothing written`);
  }
  for (let index = 0; index < snapshots.length; index++) writeFileSync(snapshots[index].path, outputs[index]);
  console.log("Wrote only the structurally verified local rows and edges.");
}
