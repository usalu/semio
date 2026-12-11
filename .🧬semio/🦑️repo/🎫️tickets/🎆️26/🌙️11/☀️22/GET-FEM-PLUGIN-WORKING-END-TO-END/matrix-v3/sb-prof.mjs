import { readFileSync } from "node:fs";
const p = JSON.parse(readFileSync(process.argv[2], "utf8")); const re = new RegExp(process.argv[3] ?? "shared-border.ts");
const byId = new Map(p.nodes.map(n => [n.id, n])); const parent = new Map(); p.nodes.forEach(n => (n.children ?? []).forEach(c => parent.set(c, n.id)));
const self = new Map(); p.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + (p.timeDeltas[i] ?? 0)));
const fn = n => `${n.callFrame.functionName || "(anon)"}:${n.callFrame.lineNumber}`;
const agg = new Map(); let total = 0;
for (const [id, t] of self) { let inside = false; for (let c = id; c; c = parent.get(c)) if (re.test(byId.get(c).callFrame.url)) { inside = true; break; } if (!inside) continue; total += t; const k = fn(byId.get(id)) + " " + byId.get(id).callFrame.url.split("/").pop().slice(0, 40); agg.set(k, (agg.get(k) ?? 0) + t); }
console.log("total ms under", re, (total / 1000).toFixed(0));
for (const [k, v] of [...agg].sort((a, b) => b[1] - a[1]).slice(0, 25)) console.log((v / 1000).toFixed(1).padStart(7), k);
