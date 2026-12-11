import { readFileSync } from "node:fs";
const p = JSON.parse(readFileSync(process.argv[2], "utf8")); const min = +process.argv[3] || 8; const pat = new RegExp(process.argv[4] || "installOwnedUiPatchTurn|onmessage");
const byId = new Map(p.nodes.map(n => [n.id, n])); const self = new Map();
p.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + p.timeDeltas[i]));
const incl = new Map(); const calc = id => { const n = byId.get(id); let t = self.get(id) ?? 0; for (const c of n.children ?? []) t += calc(c); incl.set(id, t); return t; }; calc(p.nodes[0].id);
const name = n => decodeURIComponent(`${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-2).join("/")}:${n.callFrame.lineNumber}`).replace(/\uFE0F/g, "").slice(0, 120);
const show = (id, d) => { const n = byId.get(id); const t = incl.get(id) / 1000; if (t < min) return; console.log(" ".repeat(d) + t.toFixed(0) + " " + name(n)); for (const c of (n.children ?? []).sort((a, b) => incl.get(b) - incl.get(a))) if (d < 30) show(c, d + 1); };
const seen = new Set();
for (const n of p.nodes) if (pat.test(decodeURIComponent(n.callFrame.functionName + " " + n.callFrame.url)) && incl.get(n.id) / 1000 >= min) { let anc = false; show(n.id, 0); console.log("----"); }
