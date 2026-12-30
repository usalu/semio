#!/usr/bin/env repo
/** 🧭️ Lists every unresolved `mod` or `#[path]` target in the path-dependency closure of the given Cargo manifests. */
import { existsSync, readFileSync, statSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";

const root = process.cwd();
const toml = (path: string): any => Bun.TOML.parse(readFileSync(path, "utf8"));
const workspaces = new Map<string, any>();
function workspaceOf(directory: string): [string, any] | null {
  for (let at = directory; at.startsWith(root); at = dirname(at)) {
    const manifest = join(at, "Cargo.toml");
    if (!existsSync(manifest)) continue;
    if (!workspaces.has(at)) workspaces.set(at, toml(manifest).workspace ?? null);
    if (workspaces.get(at)) return [at, workspaces.get(at)];
  }
  return null;
}
const hub = resolve(root, "🌎️hub");
const hubWorkspace = toml(join(hub, "Cargo.toml")).workspace;
const graph: Record<string, { name: string; deps: string[]; files: string[] }> = {};
let owned = new Set<string>();
const crates = new Set<string>(), queue: string[] = [], missing = new Map<string, string>(), files = new Set<string>();
for (const argument of process.argv.slice(2)) queue.push(resolve(root, argument));
while (queue.length) {
  const manifest = queue.pop()!;
  if (crates.has(manifest)) continue;
  crates.add(manifest);
  if (!existsSync(manifest)) { missing.set(manifest, "dependency"); continue; }
  files.add(manifest);
  const data = toml(manifest), directory = dirname(manifest);
  const tables = [data, ...Object.values(data.target ?? {})] as any[];
  const before = queue.length;
  owned = new Set([manifest]);
  for (const table of tables) for (const section of ["dependencies", "build-dependencies"]) for (const [name, spec] of Object.entries<any>(table[section] ?? {})) {
    if (spec?.path) queue.push(join(resolve(directory, spec.path), "Cargo.toml"));
    else if (spec?.workspace) {
      const own = workspaceOf(directory);
      const entry = hubWorkspace.dependencies?.[name]?.path ? [hub, hubWorkspace.dependencies[name]] : own && [own[0], own[1].dependencies?.[name]];
      if (entry && (entry[1] as any)?.path) queue.push(join(resolve(entry[0] as string, (entry[1] as any).path), "Cargo.toml"));
    }
  }
  const deps = queue.slice(before);
  const lib = resolve(directory, data.lib?.path ?? "src/lib.rs");
  if (existsSync(lib)) walk(lib);
  else if (data.lib?.path) missing.set(lib, manifest);
  if (typeof data.package?.build === "string") walk(resolve(directory, data.package.build));
  else if (existsSync(join(directory, "build.rs"))) walk(join(directory, "build.rs"));
  const relative = (path: string) => path.slice(root.length + 1);
  graph[relative(manifest)] = { name: data.package?.name ?? "", deps: deps.map(relative), files: [...owned].map(relative) };
}

function strip(text: string): string {
  return text.replace(/r(#*)"[\s\S]*?"\1|\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\[\s\S]|[^"\\])*"|'(?:\\.|[^'\\\n])'/g, token =>
    token.startsWith("/") ? " " : token.startsWith("\"") && /#\[\s*path\s*=\s*$/.test("") ? token : token.startsWith("'") ? "' '" : token.replace(/[{};]/g, "_"));
}

function walk(entry: string, moduleBase = dirname(entry), isRoot = true): void {
  if (owned.has(entry)) return;
  if (!existsSync(entry) || !statSync(entry).isFile()) return;
  owned.add(entry);
  files.add(entry);
  const text = strip(readFileSync(entry, "utf8"));
  const stack: { depth: number; base: string; pathBase: string }[] = [{ depth: 0, base: moduleBase, pathBase: dirname(entry) }];
  let depth = 0;
  const pattern = /((?:#\s*\[(?:[^\[\]]|\[[^\]]*\])*\]\s*)*)(?:pub(?:\([^)]*\))?\s*)?\bmod\s+(r#)?([A-Za-z_]\w*)\s*([;{])|([{}])/g;
  for (let match; (match = pattern.exec(text)); ) {
    if (match[5]) {
      depth += match[5] === "{" ? 1 : -1;
      if (stack.length > 1 && depth < stack[stack.length - 1]!.depth) stack.pop();
      continue;
    }
    const [, attributes = "", , name, opener] = match, top = stack[stack.length - 1]!;
    const test = /cfg\(\s*test\s*\)/.test(attributes);
    const mount = /#\s*\[\s*(?:cfg_attr\([^,]*,\s*)?path\s*=\s*"([^"]+)"/.exec(attributes)?.[1];
    if (opener === "{") {
      depth += 1;
      const inner = resolve(mount ? top.pathBase : top.base, mount ?? name!);
      stack.push({ depth, base: inner, pathBase: inner });
      continue;
    }
    if (test) continue;
    const candidates = mount === undefined ? [join(top.base, name + ".rs"), join(top.base, name!, "mod.rs")] : [resolve(top.pathBase, mount)];
    const child = candidates.find(existsSync);
    if (!child) { missing.set(candidates[0]!, entry); continue; }
    walk(child, mount === undefined && basename(child) === name + ".rs" ? join(dirname(child), name!) : dirname(child), false);
  }
}

console.log(`crates ${crates.size}, files ${files.size}, missing ${missing.size}`);
for (const [path, from] of missing) console.log(`MISSING ${path.slice(root.length + 1)}\n   from ${from.slice(root.length + 1)}`);
if (process.env.CLOSURE_GRAPH) await Bun.write(process.env.CLOSURE_GRAPH, JSON.stringify(graph));
if (process.env.CLOSURE_LIST) await Bun.write(process.env.CLOSURE_LIST, [...files].map(path => path.slice(root.length + 1)).join("\n"));
