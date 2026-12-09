import { readFileSync, existsSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
const seen = new Map();
const re = /(?:from\s*|import\s*\(\s*|import\s*)["'](\.[^"']+)["']/g;
function walk(f) {
  if (seen.has(f) || !existsSync(f) || !statSync(f).isFile()) return;
  const s = readFileSync(f, "utf8");
  seen.set(f, s.split("\n").length);
  for (const m of s.matchAll(re)) if (/\.(ts|mjs|js|json)$/.test(m[1])) walk(resolve(dirname(f), m[1]));
}
for (const a of process.argv.slice(2)) walk(resolve(a));
let n = 0; for (const v of seen.values()) n += v;
console.log(seen.size, n);
if (process.env.LIST) for (const [k, v] of seen) console.log(v, k);
