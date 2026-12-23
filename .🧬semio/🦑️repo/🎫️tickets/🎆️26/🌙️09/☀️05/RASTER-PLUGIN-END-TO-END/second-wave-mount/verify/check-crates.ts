/** 📦️ Every crate's source closure: unresolved `#[path]` mounts, `include_str!`/`include_bytes!` targets `semio_*` paths without a dependency and `crate::` roots a library does not declare. Usage: check-crates.ts <root> */
import { readdirSync, readFileSync, existsSync, statSync } from "node:fs";
import { basename, dirname, join, normalize, relative } from "node:path";

const root = process.argv[2]!;
const skip = new Set(["node_modules", "target", "🗑️generated", ".git"]);
const manifests: string[] = [];
const walk = (folder: string): void => {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!skip.has(entry.name)) walk(join(folder, entry.name)); }
    else if (entry.name === "Cargo.toml") manifests.push(join(folder, entry.name));
  }
};
walk(root);
const isFile = (path: string) => existsSync(path) && statSync(path).isFile();
const findings = new Set<string>();
let crates = 0, sources = 0;
for (const manifest of manifests) {
  let data: any;
  try { data = Bun.TOML.parse(readFileSync(manifest, "utf8")); } catch (error) { findings.add(`unparsable | ${relative(root, manifest)} | ${error}`); continue; }
  if (!data.package) continue;
  crates++;
  const base = dirname(manifest), kinds = ["dependencies", "dev-dependencies", "build-dependencies"];
  const tables = [data, ...Object.values<any>(data.target ?? {})].flatMap((table) => kinds.map((kind) => table[kind] ?? {}));
  const known = new Set<string>(tables.flatMap((table) => Object.keys(table)).map((name) => name.replaceAll("-", "_")));
  known.add((data.lib?.name ?? data.package.name).replaceAll("-", "_"));
  const queue = [data.lib?.path ?? "src/lib.rs", ...(data.test ?? []).flatMap((test: any) => (test.path ? [test.path] : []))].map((entry: string) => normalize(join(base, entry)));
  const seen = new Set<string>(), used = new Map<string, string>(), aliases = new Set<string>(), roots = new Map<string, string>();
  const lib = queue[0]!;
  while (queue.length) {
    const path = queue.pop()!;
    if (seen.has(path) || !isFile(path)) continue;
    seen.add(path); sources++;
    const text = readFileSync(path, "utf8").replace(/^\s*\/\/.*$/gm, ""), folder = dirname(path), stem = basename(path, ".rs");
    for (const found of text.matchAll(/extern\s+crate\s+\w+\s+as\s+(\w+)|\bas\s+(semio_\w+)/g)) aliases.add(found[1] ?? found[2]!);
    const mounted = new Set<string>();
    for (const found of text.matchAll(/#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/g)) {
      mounted.add(found[2]!);
      const target = normalize(join(folder, found[1]!));
      if (!isFile(target)) findings.add(`mount | ${relative(root, path)} | ${found[1]}`);
      queue.push(target);
    }
    for (const found of text.matchAll(/^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/gm))
      if (!mounted.has(found[1]!)) queue.push(...[join(folder, `${found[1]}.rs`), join(folder, found[1]!, "mod.rs"), join(folder, stem, `${found[1]}.rs`)].filter(isFile));
    for (const found of text.matchAll(/include(?:_str|_bytes)?!\(\s*"([^"]+)"\s*\)/g))
      if (!isFile(normalize(join(folder, found[1]!)))) findings.add(`include | ${relative(root, path)} | ${found[1]}`);
    for (const found of text.matchAll(/(?<![\w$])crate::([a-z_][a-z0-9_]*|\{[^{}]*\})/g))
      for (const name of found[1]!.replace(/[{}]/g, "").split(",")) { const head = name.trim().split(/::|\s/)[0]!; if (/^[a-z_][a-z0-9_]*$/i.test(head) && head !== "self" && !roots.has(head)) roots.set(head, relative(root, path)); }
    for (const found of text.matchAll(/(?<![\w:$."/-])(semio_[a-z0-9_]+)::/g)) if (!used.has(found[1]!)) used.set(found[1]!, relative(root, path));
  }
  if (isFile(lib)) {
    const text = readFileSync(lib, "utf8");
    for (const [name, path] of roots) if (!new RegExp(`(mod|struct|enum|fn|trait|type|const|static|macro_rules!)\\s+${name}\\b|\\buse\\b[^;]*\\b${name}\\b[^;]*;`).test(text) && !/pub use [^;]*::\*;/.test(text)) findings.add(`crate-root | ${relative(root, manifest)} | ${name} in ${path}`);
  }
  for (const [name, path] of used) if (!known.has(name) && !aliases.has(name)) findings.add(`dependency | ${relative(root, manifest)} | ${name} in ${path}`);
}
console.error(`${crates} crates, ${sources} sources`);
console.log([...findings].sort().join("\n"));
