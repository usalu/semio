import { readFileSync } from "node:fs";
const p = JSON.parse(readFileSync(process.argv[2], "utf8"));
const byId = new Map(p.nodes.map(n => [n.id, n])); const self = new Map(); const dt = p.timeDeltas;
p.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + (dt[i] ?? 0)));
const parent = new Map(); p.nodes.forEach(n => (n.children ?? []).forEach(c => parent.set(c, n.id)));
const incl = new Map(); const fn = n => `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-3).join("/")}:${n.callFrame.lineNumber}`;
for (const [id, t] of self) { const seen = new Set(); for (let c = id; c; c = parent.get(c)) { const k = fn(byId.get(c)); if (seen.has(k)) continue; seen.add(k); incl.set(k, (incl.get(k) ?? 0) + t); } }
const selfF = new Map(); for (const [id, t] of self) { const k = fn(byId.get(id)); selfF.set(k, (selfF.get(k) ?? 0) + t); }
const top = (m, n) => [...m].sort((a, b) => b[1] - a[1]).slice(0, n).map(([k, v]) => `${(v / 1000).toFixed(0).padStart(6)} ms ${k}`).join("\n");
console.log("SELF\n" + top(selfF, 30) + "\nINCL\n" + top(incl, 90));
