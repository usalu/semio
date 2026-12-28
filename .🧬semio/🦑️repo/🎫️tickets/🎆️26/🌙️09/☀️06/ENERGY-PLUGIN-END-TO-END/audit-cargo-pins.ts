/** 🧭️ Checks the authors' direct Cargo workspace members and package paths without changing locks or launching a build. */
import {existsSync} from "node:fs";
import {dirname, relative, resolve} from "node:path";
import {parse} from "smol-toml";

type Pin = Readonly<{path?: string}>;
type Dependencies = Readonly<Record<string, string | Pin>>;
type Section = Readonly<{dependencies?: Dependencies; "build-dependencies"?: Dependencies; "dev-dependencies"?: Dependencies}>;
type Manifest = Section & Readonly<{
  workspace?: Section & Readonly<{members?: readonly string[]}>;
  package?: Readonly<{workspace?: string}>;
  target?: Readonly<Record<string, Section>>;
}>;

const root = process.cwd(), names = (await Bun.stdin.text()).trim().split(/\r?\n/u).filter(Boolean);
const missing = new Map<string, Set<string>>(), invalid = new Map<string, string>();
let edges = 0;
for (const name of names) {
  const file = resolve(root, name), parent = dirname(file);
  let manifest: Manifest;
  try {manifest = parse(await Bun.file(file).text()) as Manifest;} catch (error) {invalid.set(name, String(error)); continue;}
  const entries = [manifest, ...Object.values(manifest.target ?? {})];
  if (manifest.workspace) entries.push(manifest.workspace);
  const explicit = entries.flatMap(section => [section.dependencies, section["build-dependencies"], section["dev-dependencies"]].flatMap(table => Object.entries(table ?? {})));
  const pins: [string, string][] = explicit.flatMap(([dependency, value]) => typeof value === "object" && typeof value.path === "string" ? [[dependency, value.path]] : []);
  for (const member of manifest.workspace?.members ?? []) if (!/[*?\[]/u.test(member)) pins.push(["workspace member", member]);
  if (manifest.package?.workspace !== undefined) pins.push(["package workspace", manifest.package.workspace]);
  for (const [label, pin] of pins) {
    edges++;
    const target = resolve(parent, pin, "Cargo.toml");
    if (existsSync(target)) continue;
    const path = relative(root, target), declarations = missing.get(path) ?? new Set<string>();
    declarations.add(`${name} (${label})`);
    missing.set(path, declarations);
  }
}
console.log(JSON.stringify({manifests: names.length, edges, missing: Object.fromEntries([...missing].sort().map(([path, declarations]) => [path, [...declarations]])), invalid: Object.fromEntries(invalid)}, null, 2));
process.exitCode = missing.size || invalid.size ? 1 : 0;
