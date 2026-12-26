/** 🕸️ Walks the path dependencies of the two shipped components in the copy without cargo: every manifest, inherited dependency and library file must exist. `repo <this file> <copy> <package>...` */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [rootArgument, ...packages] = process.argv.slice(2);
if (!rootArgument || !packages.length) throw Error("usage: closure.ts <copy> <package>...");
const root = resolve(rootArgument), toml = (path: string) => Bun.TOML.parse(readFileSync(path, "utf8")) as any;
const hub = toml(join(root, "🌎️hub/Cargo.toml")), missing: string[] = [], seen = new Set<string>(), queue: string[] = [];
const members = new Map<string, string>();
for (const member of hub.workspace.members as string[]) {
  const manifest = resolve(root, "🌎️hub", member, "Cargo.toml");
  if (!existsSync(manifest)) missing.push(`hub member ${member}`); else members.set(toml(manifest).package.name, manifest);
}
for (const name of packages) members.has(name) ? queue.push(members.get(name)!) : missing.push(`no hub member ${name}`);
while (queue.length) {
  const path = queue.pop()!;
  if (seen.has(path)) continue;
  seen.add(path);
  if (!existsSync(path)) { missing.push(path); continue; }
  const manifest = toml(path), directory = dirname(path);
  if (manifest.lib?.path && !existsSync(resolve(directory, manifest.lib.path))) missing.push(`library ${manifest.lib.path} of ${manifest.package.name}`);
  const owner = typeof manifest.package.workspace === "string" ? resolve(directory, manifest.package.workspace) : undefined;
  let workspaceDirectory = owner;
  for (let up = directory; !workspaceDirectory && up !== dirname(up); up = dirname(up)) if (existsSync(join(up, "Cargo.toml")) && toml(join(up, "Cargo.toml")).workspace) workspaceDirectory = up;
  const inherited = workspaceDirectory ? toml(join(workspaceDirectory, "Cargo.toml")).workspace.dependencies ?? {} : {};
  for (const table of [manifest.dependencies, manifest["build-dependencies"], ...Object.values(manifest.target ?? {}).map((row: any) => row.dependencies)]) for (const [name, value] of Object.entries<any>(table ?? {})) {
    if (value?.workspace) { const row = inherited[name]; if (!row) missing.push(`workspace dependency ${name} of ${manifest.package.name}`); else if (row.path) queue.push(resolve(workspaceDirectory!, row.path, "Cargo.toml")); }
    else if (value?.path) queue.push(resolve(directory, value.path, "Cargo.toml"));
  }
}
console.log(`${seen.size} path crates, ${missing.length} missing`);
for (const row of missing.slice(0, 40)) console.log(`missing: ${row}`);
process.exit(missing.length ? 1 : 0);
