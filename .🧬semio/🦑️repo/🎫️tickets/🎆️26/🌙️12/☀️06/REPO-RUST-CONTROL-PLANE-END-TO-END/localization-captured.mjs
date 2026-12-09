import { readFileSync, readdirSync, existsSync } from "node:fs";
import { dirname, join, normalize } from "node:path";
const changed = new Set();
for (const f of process.argv.slice(2)) for (const c of JSON.parse(readFileSync(f, "utf8")).changed) changed.add(normalize(join(process.cwd(), c.path)));
const roots = ["🧰️framework"];
const loaders = [];
const walk = (d) => { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.isSymbolicLink() || ["node_modules", "target", ".git", "🗑️generated", "🧪️tests", ".r", ".cache"].includes(e.name)) continue; const p = join(d, e.name); if (e.isDirectory()) walk(p); else if (/\.(mjs|ts|cjs)$/u.test(e.name)) { const t = readFileSync(p, "utf8"); if (/runtimeSourceUrlV1\(/u.test(t)) loaders.push([p, t]); } } };
for (const r of roots) walk(join(process.cwd(), r));
const hits = new Map();
for (const [p, t] of loaders) for (const m of t.matchAll(/new URL\(\s*["']([^"']+\.(?:mjs|ts|cjs))["']/gu)) { const target = normalize(join(dirname(p), m[1])); if (changed.has(target)) hits.set(target, p); }
for (const [t, p] of hits) console.log(t.slice(-90), "<-", p.slice(-60));
console.log(hits.size, "of", changed.size, "changed files are loaded as captured sources by", loaders.length, "loaders");
