/** 🪢️ Compares a Cargo lock's local dependency edges against authored package declarations. */
import {dirname, relative, resolve} from "node:path";
import {parse} from "smol-toml";

type Pin = string | {path?: string; package?: string; workspace?: boolean};
type Section = {dependencies?: Record<string, Pin>; "build-dependencies"?: Record<string, Pin>; "dev-dependencies"?: Record<string, Pin>};
type Manifest = Section & {package?: {name?: string; workspace?: string}; workspace?: Section; target?: Record<string, Section>};
type Lock = {package: Array<{name: string; source?: string; dependencies?: string[]}>};
const [lockPath, metadataPath] = process.argv.slice(2);
if (!lockPath || !metadataPath) throw Error("Expected the lock file and the matching Cargo metadata --no-deps output");
const authored = new Map<string, Manifest>();
for (const name of (await Bun.stdin.text()).trim().split(/\r?\n/u).filter(Boolean)) {
  authored.set(resolve(name), parse(await Bun.file(name).text()) as Manifest);
}
const metadata = await Bun.file(metadataPath).json() as {packages: Array<{name: string}>};
const members = new Set(metadata.packages.map(row => row.name));
const lock = parse(await Bun.file(lockPath).text()) as Lock;
const local = new Map(lock.package.filter(row => row.source === undefined).map(row => [row.name, row]));
const declared = new Map<string, string[]>();
for (const [file, manifest] of authored) {
  const name = manifest.package?.name;
  if (name && local.has(name)) declared.set(name, [...declared.get(name) ?? [], file]);
}
const workspace = (file: string, manifest: Manifest): Manifest["workspace"] => {
  const path = manifest.package?.workspace;
  if (path !== undefined) return authored.get(resolve(dirname(file), path, "Cargo.toml"))?.workspace;
  for (let directory = dirname(file); directory !== dirname(directory); directory = dirname(directory)) {
    const root = authored.get(resolve(directory, "Cargo.toml"))?.workspace;
    if (root !== undefined) return root;
  }
};
const required = new Map<string, string[]>(), obsolete = new Map<string, string[]>();
for (const [name, files] of declared) {
  if (files.length !== 1) continue;
  const [file] = files as [string], manifest = authored.get(file)!, workspaceManifest = workspace(file, manifest);
  const tables = [manifest, ...Object.values(manifest.target ?? {})].flatMap(section => [section.dependencies, section["build-dependencies"], ...(members.has(name) ? [section["dev-dependencies"]] : [])]);
  const paths = new Set<string>();
  for (const [key, spec] of tables.flatMap(table => Object.entries(table ?? {}))) {
    const pin = typeof spec === "object" && spec.workspace ? workspaceManifest?.dependencies?.[key] : spec;
    if (typeof pin === "object" && pin.path !== undefined) paths.add(pin.package ?? key);
  }
  const pinned = new Set(local.get(name)!.dependencies?.map(edge => edge.split(" ")[0]!).filter(edge => local.has(edge)) ?? []);
  const needed = [...paths].filter(edge => !pinned.has(edge)), extra = [...pinned].filter(edge => !paths.has(edge));
  if (needed.length) required.set(name, needed.sort());
  if (extra.length) obsolete.set(name, extra.sort());
}
console.log(JSON.stringify({lockPackages: lock.package.length, localPackages: local.size, required: Object.fromEntries(required), obsolete: Object.fromEntries(obsolete), ambiguous: Object.fromEntries([...declared].filter(([, files]) => files.length > 1).map(([name, files]) => [name, files.map(file => relative(process.cwd(), file))]))}, null, 2));
