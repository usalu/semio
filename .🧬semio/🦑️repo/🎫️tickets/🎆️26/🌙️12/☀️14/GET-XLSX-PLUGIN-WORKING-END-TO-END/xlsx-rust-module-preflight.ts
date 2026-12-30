/** 🧭 Checks direct Rust module paths in the XLSX build's shared Store, plugin and product source owners. */
import assert from "node:assert/strict";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";

const [argument] = process.argv.slice(2);
assert(argument, "Provide the checkout or captured source root.");
const root = resolve(argument);
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const owners = [
  join(os, "🏪️store"),
  join(os, "🔌️plugin"),
  "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx",
];
const pathAttribute = /^#\[\s*path\s*=\s*"([^"\\]+)"\s*\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+([a-zA-Z0-9_]+)\s*;/gmu;
const includePath = /\binclude_(str|bytes)!\(\s*"([^"\\]+)"\s*\)/gmu;
const pending: string[] = [];
let sources = 0;
let checked = 0;
let included = 0;
for (const owner of owners) {
  const pattern = new Bun.Glob("**/*.rs");
  for await (const source of pattern.scan({ cwd: join(root, owner), absolute: true })) {
    const body = await Bun.file(source).text();
    sources++;
    const moduleEdges = Array.from(body.matchAll(pathAttribute), ([, path, module]) => ({ path, label: module, include: false }));
    const includeEdges = Array.from(body.matchAll(includePath), ([, method, path]) => ({ path, label: "include_" + method, include: true }));
    for (const { path, label, include } of [...moduleEdges, ...includeEdges]) {
      const expected = resolve(dirname(source), path);
      const entry = relative(root, expected);
      assert(entry !== ".." && !entry.startsWith(".." + sep) && !isAbsolute(entry), "Rust module leaves source root");
      if (include) included++; else checked++;
      if (!(await Bun.file(expected).exists())) pending.push(relative(root, source) + " :: " + label + " -> " + entry);
    }
  }
}
assert(sources > 0 && checked > 0, "Rust source owners are absent");
console.log(JSON.stringify({ root, sources, checked, included, missing: pending.length }));
for (const p of pending.slice(0, 60)) console.log(p);
if (pending.length) process.exitCode = 1;
