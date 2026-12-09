import { readFileSync } from "node:fs";
const r = JSON.parse(readFileSync(process.argv[2]!, "utf8"));
const m: Record<string, number> = {};
for (const x of r.summary.violations) if (x.rule.name.startsWith("no-cross-package-relative-")) { const k = x.rule.name.slice(26); m[k] = (m[k] ?? 0) + 1; }
console.log(Object.entries(m).sort((a, b) => b[1] - a[1]));
