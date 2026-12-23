/** 🧭️ Follows every Hub crate and its path dependencies the way the cut composes them and lists module and include paths that no file answers. Nothing is compiled: it finds missing files, not missing names. Usage: bun <this file> [tree …] (the first tree that has a file wins; default ~/.rb/rm then ~/.rb/pg) */
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, normalize } from "node:path";

const trees = process.argv.length > 2 ? process.argv.slice(2) : [`${process.env.HOME}/.rb/rm`, `${process.env.HOME}/.rb/pg`];
const find = (relative: string) => trees.map(tree => join(tree, relative)).find(existsSync);
const load = (relative: string) => Bun.TOML.parse(readFileSync(find(relative)!, "utf8")) as any;
const queue = ["🌎️hub/📦️packages/🦀️rust", "🌎️hub/🧩️compositions/📸️remodel/📦️packages/🦀️rust"];
const crates = new Set<string>(), visited = new Set<string>(), missing = new Set<string>();

function dependencies(manifest: any, directory: string): string[] {
  return [manifest, ...Object.values<any>(manifest.target ?? {})].flatMap(table =>
    ["dependencies", "build-dependencies"].flatMap(section =>
      Object.entries<any>(table[section] ?? {}).flatMap(([name, entry]) => {
        if (entry?.workspace) {
          const owner = join(directory, manifest.package?.workspace ?? "."), shared = load(join(owner, "Cargo.toml")).workspace?.dependencies?.[name];
          return shared?.path ? [join(owner, shared.path)] : [];
        }
        return entry?.path ? [join(directory, entry.path)] : [];
      })));
}

function follow(relative: string): void {
  if (visited.has(relative)) return;
  visited.add(relative);
  const path = find(relative);
  if (path === undefined) return void missing.add(relative);
  if (!relative.endsWith(".rs")) return;
  const text = readFileSync(path, "utf8").replace(/^\s*\/\/.*$/gm, ""), directory = dirname(relative);
  for (const [, test, target] of text.matchAll(/(#\[cfg\([^\n]*test[^\n]*\)\]\s*)?#\[path\s*=\s*"([^"]+)"\]/g)) if (!test && !target!.includes("🧪️")) follow(join(directory, target!));
  for (const [, target] of text.matchAll(/\b(?:include|include_str|include_bytes)!\(\s*"([^"]+)"/g)) if (!target!.includes("🧪️") && !target!.includes("🧫️")) follow(join(directory, target!));
}

while (queue.length > 0) {
  const directory = normalize(queue.pop()!);
  if (crates.has(directory)) continue;
  crates.add(directory);
  if (find(`${directory}/Cargo.toml`) === undefined) {
    missing.add(`${directory}/Cargo.toml`);
    continue;
  }
  const manifest = load(`${directory}/Cargo.toml`);
  queue.push(...dependencies(manifest, directory));
  for (const target of [manifest.lib, ...(manifest.bin ?? [])]) if (target?.path) follow(join(directory, target.path));
}

console.log(`${crates.size} crates, ${visited.size} files followed, ${missing.size} missing`);
for (const relative of [...missing].sort()) console.log(`missing ${relative}`);
const later = [...visited].filter(relative => find(relative) !== undefined && !existsSync(join(trees[0]!, relative))).sort();
console.log(`${later.length} followed files come from a later tree`);
for (const relative of later.slice(0, 20)) console.log(`later ${relative}`);
