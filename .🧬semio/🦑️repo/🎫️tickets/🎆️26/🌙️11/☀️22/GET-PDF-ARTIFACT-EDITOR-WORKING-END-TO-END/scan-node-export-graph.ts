/** 🕸️ Static Node/Bun-side named-import check (en) / statische Prüfung benannter Importe der Bun-Seite (de): walks relative imports from the repo tooling roots (default: root `📜️script.ts`, the `framework.schema` generate script, the cargo execution script; extra roots or globs as arguments) with `Bun.Transpiler`, resolves `export *` / `export {..} from` and prints each runtime named import whose target module lacks the export. Bare packages and type-only imports are skipped.
 * Usage: `repo ./scan-node-export-graph.ts [rootFile…]` (paths relative to the workspace root; exit code 1 when imports are missing).
 * @see ./scan-export-graph.ts */
import { existsSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const root = resolve(process.env.SEMIO_WORKSPACE_ROOT ?? process.cwd());
const L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const roots = (process.argv.length > 2 ? process.argv.slice(2) : [
  "📜️script.ts",
  "🧰️framework/🔨️modules/🧬️schema/📦️packages/🦀️rust/📜️script.ts",
  `${L}/🏃️process/🦀️cargo/🏃️execution/📜️script.ts`,
  "🧰️framework/🔨️modules/🏃️process/**/🔌️provider*/🟦️.ts", // provider modules are designated by path at run time, so no import reaches them
  "🧰️framework/🔨️modules/🏃️process/💾️state/**/🟦️.ts",
]).flatMap(p => p.includes("*") ? [...new Bun.Glob(p).scanSync({ cwd: root })].filter(f => !f.includes("node_modules") && !f.includes("🧪️tests")).map(f => resolve(root, f)) : [resolve(root, p)]);
const transpilers = { ts: new Bun.Transpiler({ loader: "ts" }), tsx: new Bun.Transpiler({ loader: "tsx" }) };
type Mod = { exports: Set<string>; stars: string[]; named: { names: string[]; from: string }[]; error?: string };
const mods = new Map<string, Mod | null>();
const clean = (s: string) => s.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:"'`\\])\/\/[^\n]*/g, "$1");
const names = (list: string) => list.split(",").map(p => p.trim()).filter(p => p && !/^type\s/.test(p)).map(p => p.split(/\s+as\s+/)[0]!.trim());
const exts = ["", ".ts", ".tsx", ".js", ".mjs", "/🟦️.ts", "/index.ts"];
function resolveSpec(from: string, spec: string): string | undefined {
  if (!spec.startsWith(".")) return undefined;
  const base = resolve(dirname(from), spec);
  return exts.map(e => base + e).find(p => existsSync(p) && statSync(p).isFile());
}
const queue: string[] = [...roots];
const missing: string[] = [];
async function load(file: string): Promise<Mod | null> {
  if (mods.has(file)) return mods.get(file)!;
  mods.set(file, null);
  if (!/\.(tsx?|[mc]?js)$/.test(file)) return null;
  const mod: Mod = { exports: new Set(), stars: [], named: [] };
  mods.set(file, mod);
  let code: string;
  try { code = await Bun.file(file).text(); } catch (e) { mod.error = String(e); return mod; }
  const transpiler = file.endsWith("x") ? transpilers.tsx : transpilers.ts;
  code = code.replace(/^#!.*/, "");
  try { for (const e of transpiler.scan(code).exports) mod.exports.add(e); for (const i of transpiler.scanImports(code)) { const t = resolveSpec(file, i.path); if (t) queue.push(t); } } catch (e) { mod.error = String(e); }
  const src = clean(code);
  for (const m of src.matchAll(/\bexport\s*\*\s*from\s*["']([^"']+)["']/g)) mod.stars.push(m[1]!);
  for (const m of src.matchAll(/\bexport\s*\*\s*as\s+(\w+)\s*from/g)) mod.exports.add(m[1]!);
  for (const m of src.matchAll(/(?<!\btype\s)\bexport\s*\{([^}]*)\}\s*from\s*["']([^"']+)["']/g)) {
    if (/\bexport\s+type\s*\{/.test(m[0])) continue;
    for (const p of m[1]!.split(",")) { const n = p.trim(); if (n && !/^type\s/.test(n)) mod.exports.add(n.split(/\s+as\s+/).pop()!); }
    mod.named.push({ names: names(m[1]!), from: m[2]! });
  }
  for (const m of src.matchAll(/\bimport\s*(?!type\b)(?:(\w+)\s*,?\s*)?(?:\{([^}]*)\})?\s*from\s*["']([^"']+)["']/g)) {
    const n = names(m[2] ?? "");
    if (m[1]) n.push("default");
    if (n.length) mod.named.push({ names: n, from: m[3]! });
  }
  return mod;
}
const has = async (file: string, name: string, seen = new Set<string>()): Promise<boolean | undefined> => {
  if (seen.has(file)) return false;
  seen.add(file);
  const mod = await load(file);
  if (!mod) return undefined;
  if (mod.exports.has(name)) return true;
  if (name === "default") return false;
  let unknown = false;
  for (const s of mod.stars) {
    const t = resolveSpec(file, s);
    if (!t) { unknown = true; continue; }
    const r = await has(t, name, seen);
    if (r) return true;
    if (r === undefined) unknown = true;
  }
  return unknown ? undefined : false;
};
const done = new Set<string>();
while (queue.length) {
  const file = queue.pop()!;
  if (done.has(file)) continue;
  done.add(file);
  const mod = await load(file);
  if (!mod) continue;
  if (mod.error) missing.push(`${file.replace(root + "/", "")}: PARSE ${mod.error.split("\n")[0]}`);
  for (const { names: ns, from } of mod.named) {
    const t = resolveSpec(file, from);
    if (!t) { if (from.startsWith(".")) missing.push(`${file.replace(root + "/", "")}: unresolved ${from}`); continue; }
    for (const n of ns) if ((await has(t, n)) === false) missing.push(`${file.replace(root + "/", "")}: '${n}' not exported by ${t.replace(root + "/", "")}`);
  }
}
console.log(`scanned ${done.size} modules from ${roots.length} roots`);
console.log(missing.length ? [...new Set(missing)].join("\n") : "clean");
process.exit(missing.length ? 1 : 0);
