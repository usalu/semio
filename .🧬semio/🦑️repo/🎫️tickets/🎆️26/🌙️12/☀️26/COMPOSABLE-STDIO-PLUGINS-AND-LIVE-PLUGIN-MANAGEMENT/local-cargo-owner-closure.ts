import fs from 'node:fs';
import {dirname, join, relative, resolve} from 'node:path';

const filter = process.env.SEMIO_OWNER_CLOSURE_NAME;
const roots = process.argv.slice(2).map(path => resolve(path));
const packages = new Map<string, Record<string, any>>();
const incidents = new Set<string>();
const active = new Set<string>();
const complete = new Set<string>();
let edges = 0;
const parents = new Map<string,string>();

function read(path: string) {
  const prior = packages.get(path);
  if (prior) return prior;
  const manifest = Bun.TOML.parse(fs.readFileSync(path, 'utf8')) as Record<string, any>;
  packages.set(path, manifest);
  return manifest;
}

function workspace(path: string, manifest: Record<string, any>) {
  if (manifest.workspace) return path;
  const explicit = manifest.package?.workspace;
  if (explicit) return resolve(dirname(path), explicit, 'Cargo.toml');
  for (let dir = dirname(path); dirname(dir) !== dir; dir = dirname(dir)) {
    const candidate = join(dir, 'Cargo.toml');
    if (fs.existsSync(candidate) && read(candidate).workspace) return candidate;
  }
}

function visit(path: string, ancestry: readonly string[]) {
  if (complete.has(path)) return;
  if (active.has(path)) {
    const cycle = [...ancestry.slice(ancestry.indexOf(path)), path].map(path => read(path).package?.name ?? path);
    incidents.add('cycle: ' + cycle.join(' → '));
    return;
  }
  active.add(path);
  const manifest = read(path);
  const ws = workspace(path, manifest);
  for (const [name, dependency] of Object.entries(manifest.dependencies ?? {}) as [string, any][]) {
    if (typeof dependency !== 'object' || dependency.optional) continue;
    const def = dependency.workspace && ws ? read(ws).workspace.dependencies?.[name] : dependency;
    if (dependency.workspace && def === undefined) {
      incidents.add('unresolved workspace dependency: ' + manifest.package.name + ' → ' + name);
    }
    if (!def?.path) continue;
    const target = resolve(dirname(dependency.workspace ? ws! : path), def.path, 'Cargo.toml');
    if (!fs.existsSync(target)) {
      incidents.add('missing local dependency: ' + relative(process.cwd(), path) + ' → ' + relative(process.cwd(), target));
      continue;
    }
    const actual = read(target).package?.name;
    if (actual !== (def.package ?? name)) incidents.add('dependency identity mismatch: ' + manifest.package.name + ' → ' + name + ' (' + actual + ')');
    edges++;
    if (!parents.has(target)) parents.set(target, path);
    visit(target, [...ancestry, path]);
  }
  active.delete(path);
  complete.add(path);
}

for (const root of roots) visit(root, []);
console.log(JSON.stringify({roots: roots.map(path => read(path).package?.name), packages: complete.size, edges, findings: [...incidents]}));
if (filter) for (const manifest of complete) {
  const name = read(manifest).package?.name;
  if (name?.includes(filter)) {
    const chain = [manifest];
    for (let parent = parents.get(manifest); parent && !chain.includes(parent); parent = parents.get(parent)) chain.push(parent);
    console.log(JSON.stringify({name, manifest: relative(process.cwd(), manifest), chain: chain.map(path => read(path).package?.name)}));
  }
}
if (incidents.size) process.exitCode = 1;
