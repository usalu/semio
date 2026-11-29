import { readFileSync } from "node:fs";
const p = JSON.parse(readFileSync(process.argv[2], "utf8"));
const byId = new Map(p.nodes.map((n) => [n.id, n]));
const self = new Map();
const dt = p.timeDeltas;
p.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + dt[i]));
const byName = new Map();
for (const [id, t] of self) { const n = byId.get(id); const k = n.callFrame.functionName || `(${n.callFrame.url}:${n.callFrame.lineNumber})`; byName.set(k, (byName.get(k) ?? 0) + t); }
const total = [...byName.values()].reduce((a, b) => a + b, 0);
console.log("total ms", total / 1000);
[...byName].sort((a, b) => b[1] - a[1]).slice(0, Number(process.argv[3] ?? 40)).forEach(([k, t]) => console.log((t / 1000).toFixed(0).padStart(7), (100 * t / total).toFixed(1).padStart(5) + "%", k));
