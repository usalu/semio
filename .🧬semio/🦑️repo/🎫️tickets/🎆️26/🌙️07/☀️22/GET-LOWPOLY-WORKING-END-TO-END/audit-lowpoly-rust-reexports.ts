/** 🔬️ Checks explicit local Rust re-export lists against the published donor source closure. */
import assert from "node:assert/strict";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const [checkout, ...scopes] = process.argv.slice(2);
assert(checkout && scopes.length);
const root = resolve(checkout);
const manifests = new Set<string>();
for (const scope of scopes) {
  const directory = resolve(root, scope);
  assert(!isAbsolute(relative(root, directory)) && !relative(root, directory).startsWith(".."));
  for (const name of new Bun.Glob("**/Cargo.toml").scanSync({ cwd: directory, onlyFiles: true })) {
    if (!name.split("/").some(part => ["target", "node_modules", ".git", ".cache"].includes(part))) manifests.add(join(directory, name));
  }
}
type Manifest = {
  package?: { name?: string };
  lib?: { path?: string };
};
const libraries = new Map<string, { root: string; source: Map<string, string> }>();
for (const path of manifests) {
  const manifest = Bun.TOML.parse(await Bun.file(path).text()) as Manifest;
  if (!manifest.package?.name) continue;
  const source = resolve(dirname(path), manifest.lib?.path ?? "src/lib.rs");
  if (!(await Bun.file(source).exists())) continue;
  const alias = manifest.package.name.replaceAll("-", "_");
  assert(!libraries.has(alias), alias);
  libraries.set(alias, { root: source, source: new Map() });
}

for (const owner of libraries.values()) {
  const waiting = [owner.root];
  while (waiting.length) {
    const path = waiting.pop()!;
    if (owner.source.has(path)) continue;
    const source = await Bun.file(path).text();
    owner.source.set(path, source);
    for (const next of source.matchAll(/#\[path\s*=\s*"([^"]+)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;/gu)) {
      if (next[1]!.includes("🧪") || /(?:^|\/)tests?(?:\/|\.)/u.test(next[1]!)) continue;
      const child = resolve(dirname(path), next[1]!);
      if (await Bun.file(child).exists()) waiting.push(child);
    }
    assert(owner.source.size < 500);
  }
}

const surfaces = new Map<string, { text: string; exports: readonly string[] }>();
for (const [name, owner] of libraries) {
  const text = [...owner.source.values()].join("\n");
  const aliases = new Map([...text.matchAll(/(?:^|\n)\s*pub use (semio_\w+)(?:::\w+)* as (\w+);/gu)]
    .map(match => [match[2]!, match[1]!]));
  const exports = [...text.matchAll(/(?:^|\n)\s*pub use (\w+)(?:::\w+)*::\*;/gu)]
    .flatMap(match => {
      const library = aliases.get(match[1]!) ?? match[1]!;
      return libraries.has(library) ? [library] : [];
    });
  surfaces.set(name, { text, exports });
}

function hasSymbol(library: string, symbol: RegExp, visited = new Set<string>()): boolean {
  const surface = surfaces.get(library);
  if (!surface || visited.has(library)) return false;
  visited.add(library);
  return symbol.test(surface.text) || surface.exports.some(donor => hasSymbol(donor, symbol, visited));
}

const errors: { consumer: string; donor: string; name: string; path: string }[] = [];
let checked = 0;
for (const [consumer, owner] of libraries) for (const [path, source] of owner.source) {
  for (const match of source.matchAll(/(?:^|\n)\s*pub use (semio_\w+)::\{([^{}]+)\};/gu)) {
    const donor = libraries.get(match[1]!);
    if (!donor) continue;
    for (const field of match[2]!.split(",")) {
      const expected = /^([A-Z][A-Za-z0-9_]{2,})(?:\s+as\s+\w+)?$/u.exec(field.trim())?.[1];
      if (!expected) continue;
      checked++;
      const symbol = new RegExp("\\b" + expected + "\\b", "u");
      if (!hasSymbol(match[1]!, symbol)) errors.push({ consumer, donor: match[1]!, name: expected, path: relative(root, path) });
    }
  }
}
console.log(JSON.stringify({ libraries: libraries.size, files: [...libraries.values()].reduce((sum, item) => sum + item.source.size, 0), checked, errors }, null, 2));
process.exitCode = Number(errors.length > 0);
