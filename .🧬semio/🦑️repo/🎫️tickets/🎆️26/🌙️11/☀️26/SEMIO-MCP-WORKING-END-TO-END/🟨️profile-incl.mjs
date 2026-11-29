import { readFileSync } from "node:fs";
const p = JSON.parse(readFileSync(process.argv[2], "utf8"));
const byId = new Map(p.nodes.map((n) => [n.id, n]));
const parent = new Map();
for (const n of p.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
const incl = new Map(); let total = 0;
const nm = (id) => byId.get(id).callFrame.functionName;
p.samples.forEach((id, i) => {
  const dt = p.timeDeltas[i];
  if (!nm(id).startsWith("wasm-function")) { if (!/^(imports|values?|wasm-to-js)/.test(nm(id))) { /* other js */ } }
  total += dt; const seen = new Set();
  for (let cur = id; cur !== undefined; cur = parent.get(cur)) { const k = nm(cur); if (seen.has(k)) continue; seen.add(k); incl.set(k, (incl.get(k) ?? 0) + dt); }
});
console.log("total", total / 1000);
const rows = [...incl].filter(([k]) => k.startsWith("wasm-function")).sort((a, b) => b[1] - a[1]).slice(0, Number(process.argv[3] ?? 80));
console.log(rows.map(([k, t]) => `${(t / 1000).toFixed(0).padStart(6)} ${k.replace(/wasm-function\[(\d+)\]/, "$1")}`).join("\n"));
