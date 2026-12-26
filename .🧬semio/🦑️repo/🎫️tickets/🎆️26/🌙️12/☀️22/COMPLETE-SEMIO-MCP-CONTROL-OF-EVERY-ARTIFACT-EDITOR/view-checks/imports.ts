/** 🔗️ Named relative imports of the view whose target file or export is missing, without those live has as well: bun imports.ts */
import { readdirSync, readFileSync, existsSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
const root = "/Users/ueli/Documents/semio/", trees = { view: root + ".cache/live-tree/view/", live: root };
const T = { ts: new Bun.Transpiler({ loader: "ts" }), tsx: new Bun.Transpiler({ loader: "tsx" }) };
const text = new Map<string, string>(), names = new Map<string, Set<string> | null>();
const read = (p: string) => { if (!text.has(p)) text.set(p, readFileSync(p, "utf8")); return text.get(p)!; };
function exported(p: string, seen = new Set<string>()): Set<string> | null {
  if (names.has(p)) return names.get(p)!; if (seen.has(p)) return new Set(); seen.add(p);
  const t = read(p), out = new Set<string>(); let open = false;
  for (const m of t.matchAll(/export\s+(?:declare\s+)?(?:async\s+)?(?:abstract\s+)?(?:const\s+enum|const|let|var|function\*?|class|type|interface|enum|namespace)\s+([\w$]+)/g)) out.add(m[1]!);
  for (const m of t.matchAll(/export\s+(?:declare\s+)?(?:const|let|var)\s+[{\[]([^=]*)[}\]]\s*=/g)) for (const n of m[1]!.split(",")) out.add(n.split(":").pop()!.replace("...", "").trim());
  for (const m of t.matchAll(/export\s+(?:const|let|var)\s+[^;\n]*/g)) for (const n of m[0].matchAll(/[,\s]([\w$]+)\s*(?::[^=,]+)?=/g)) out.add(n[1]!);
  for (const m of t.matchAll(/export\s+(?:type\s+)?\{([^}]*)\}/g)) for (const n of m[1]!.split(",")) { const x = n.trim().replace(/^type\s+/, "").split(/\s+as\s+/).pop()!.trim(); if (x) out.add(x); }
  if (/export\s+default/.test(t)) out.add("default");
  for (const m of t.matchAll(/export\s+(?:type\s+)?\*\s*(?:as\s+([\w$]+)\s*)?from\s*["']([^"']+)["']/g)) { if (m[1]) { out.add(m[1]); continue; } if (!m[2]!.startsWith(".")) { open = true; continue; } const q = resolve(dirname(p), m[2]!); if (!existsSync(q) || !/\.tsx?$/.test(q)) { open = true; continue; } const e = exported(q, seen); if (e) e.forEach(x => out.add(x)); else open = true; }
  const r = open ? null : out; names.set(p, r); return r;
}
function faults(p: string): string[] { const t = read(p), out: string[] = [];
  for (const m of t.matchAll(/(?:^|[\n;])\s*(?:import|export)\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*["'](\.[^"']+)["']/g)) { const q = resolve(dirname(p), m[2]!.split("?")[0]!); if (!/\.tsx?$/.test(q)) continue; if (!existsSync(q)) { out.push(`no file ${m[2]}`); continue; } const e = exported(q); if (!e) continue; for (const n of m[1]!.replace(/\/\*.*?\*\/|\/\/.*$/gms, "").split(",")) { const x = n.trim().replace(/^type\s+/, "").split(/\s+as\s+/)[0]!.trim(); if (x && !e.has(x)) out.push(`${x} not in ${m[2]}`); } }
  return out; }
let n = 0, k = 0; const walk = (f: string) => { for (const e of readdirSync(f, { withFileTypes: true })) { const p = f + "/" + e.name; if (e.isDirectory()) { if (!["node_modules", "target", ".git", "🗑️generated"].includes(e.name)) walk(p); } else if (/\.tsx?$/.test(e.name)) { n++; const a = faults(p); if (!a.length) continue; const r = p.slice(trees.view.length), l = root + r, b = existsSync(l) ? new Set(faults(l)) : new Set<string>(), fresh = a.filter(x => !b.has(x)); k += a.length - fresh.length; if (fresh.length) console.log(r, "\n    ", fresh.slice(0, 4).join(" | ")); } } };
for (const t of ["🧰️framework", "🌎️hub", "✏️s"]) walk(trees.view + t); console.log(n, "files;", k, "more hits that live has as well");
