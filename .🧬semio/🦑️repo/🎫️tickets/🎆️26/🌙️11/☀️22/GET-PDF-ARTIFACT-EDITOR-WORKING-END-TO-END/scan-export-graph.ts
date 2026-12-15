/** 🕸️ Whole-graph named-import check against the running Vite dev host: crawls every module reachable from the browser entry through the host's own (alias-resolved) transforms and reports each `import { X } from "m"` where `m` has no export `X` (honouring `export *`). Prebundled/bare packages are skipped.
 * Usage: `bun scan-export-graph.ts [host=http://127.0.0.1:6260] [entryPath]` (host must be running; first run transforms ~1500 modules).
 * @see ./serve-pdf-native.ts */
const host = process.argv[2] ?? "http://127.0.0.1:6260";
const html = await (await fetch(host + "/")).text();
const entry = process.argv[3] ?? html.match(/<script type="module" src="(\/@fs\/[^"]+)"/)![1]!;
const transpiler = new Bun.Transpiler({ loader: "tsx" });
type Mod = { exports: Set<string>; stars: string[]; imports: { names: string[]; from: string; star: boolean }[]; error?: string };
const mods = new Map<string, Mod>();
const skip = (u: string) => !/^\/[^;]/.test(u) || u.includes("/.cache/") || /^(\/node_modules\/|\/@vite\/|\/@id\/|\/@react-refresh|data:|https?:)/.test(u) || u.includes("/node_modules/");
const norm = (from: string, spec: string) => new URL(spec, host + from).pathname + new URL(spec, host + from).search;
const clean = (s: string) => s.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/[^\n]*/g, "");
let active = 0;
const waiting: (() => void)[] = [];
async function gate<T>(run: () => Promise<T>): Promise<T> {
  while (active >= 6) await new Promise<void>(r => waiting.push(r));
  active++;
  try { return await run(); } finally { active--; waiting.shift()?.(); }
}
async function load(url: string): Promise<void> {
  if (mods.has(url)) return;
  const mod: Mod = { exports: new Set(), stars: [], imports: [] };
  mods.set(url, mod);
  let res: Response | undefined;
  for (let attempt = 0; attempt < 4 && !res; attempt++) try { res = await gate(() => fetch(host + url)); } catch { await Bun.sleep(200 * (attempt + 1)); }
  if (!res) { mod.error = "fetch failed"; return; }
  if (!res.ok) { mod.error = `HTTP ${res.status}`; return; }
  if (!/javascript|typescript/.test(res.headers.get("content-type") ?? "")) return;
  const code = await gate(() => res.text());
  try { for (const e of transpiler.scan(code).exports) mod.exports.add(e); } catch (e) { mod.error = String(e); }
  const src = clean(code);
  for (const m of src.matchAll(/\bexport\s*\*\s*from\s*["']([^"']+)["']/g)) mod.stars.push(m[1]!);
  for (const m of src.matchAll(/\bexport\s*\*\s*as\s+(\w+)\s*from/g)) mod.exports.add(m[1]!);
  for (const m of src.matchAll(/\bexport\s*\{([^}]*)\}\s*from\s*["']([^"']+)["']/g)) {
    for (const part of m[1]!.split(",")) { const n = part.trim().split(/\s+as\s+/).pop()!; if (n) mod.exports.add(n); }
    mod.imports.push({ names: m[1]!.split(",").map(p => p.trim().split(/\s+as\s+/)[0]!).filter(Boolean), from: m[2]!, star: false });
  }
  for (const m of src.matchAll(/\bimport\s*(?:(\w+)\s*,?\s*)?(?:\{([^}]*)\})?\s*(?:\*\s*as\s+\w+)?\s*from\s*["']([^"']+)["']/g)) {
    const names = (m[2] ?? "").split(",").map(p => p.trim().split(/\s+as\s+/)[0]!).filter(Boolean);
    if (m[1]) names.push("default");
    mod.imports.push({ names, from: m[3]!, star: false });
  }
  for (const m of src.matchAll(/(?:\bimport\s*["']|\bimport\(\s*["'])([^"']+)["']/g)) mod.imports.push({ names: [], from: m[1]!, star: false });
  const targets = [...mod.stars, ...mod.imports.map(i => i.from)].filter(s => /^[./]/.test(s)).map(s => norm(url, s)).filter(u => !skip(u));
  await Promise.all([...new Set(targets)].map(load));
}
await load(entry);
const resolved = (url: string, name: string, seen = new Set<string>()): boolean => {
  if (seen.has(url)) return false;
  seen.add(url);
  const m = mods.get(url);
  if (!m || m.error) return true;
  if (m.exports.has(name)) return true;
  return name !== "default" && m.stars.some(s => { const u = norm(url, s); return skip(u) || resolved(u, name, seen); });
};
let bad = 0;
for (const [url, m] of mods) {
  if (m.error) { console.log(`ERROR ${url}: ${m.error}`); bad++; }
  for (const imp of m.imports) {
    const target = norm(url, imp.from);
    if (skip(target)) continue;
    for (const n of imp.names) if (!resolved(target, n)) { console.log(`MISSING ${n}\n  in   ${decodeURIComponent(target)}\n  from ${decodeURIComponent(url)}`); bad++; }
  }
}
console.log(`${mods.size} modules scanned, ${bad} problems`);
process.exit(bad ? 1 : 0);
