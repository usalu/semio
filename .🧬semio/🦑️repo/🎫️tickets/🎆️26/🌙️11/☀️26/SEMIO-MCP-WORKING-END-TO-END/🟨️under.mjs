import fs from "node:fs";
const [, , dir, rootIdx, topN] = process.argv;
const f = fs.readdirSync(dir).find((x) => x.endsWith(".cpuprofile"));
const p = JSON.parse(fs.readFileSync(dir + "/" + f));
const byId = new Map(p.nodes.map((n) => [n.id, n])); const parent = new Map();
for (const n of p.nodes) for (const c of n.children ?? []) parent.set(c, n.id);
const self = {}; const incl = {}; let tot = 0;
p.samples.forEach((id, i) => {
  const dt = p.timeDeltas[i]; let under = false; const seen = new Set();
  for (let c = id; c !== undefined; c = parent.get(c)) { const nm = byId.get(c).callFrame.functionName; if (nm === `wasm-function[${rootIdx}]`) under = true; }
  if (!under) return;
  tot += dt; const nm = byId.get(id).callFrame.functionName;
  if (nm.startsWith("wasm-function")) self[nm] = (self[nm] ?? 0) + dt;
  for (let c = id; c !== undefined; c = parent.get(c)) { const n2 = byId.get(c).callFrame.functionName; if (n2.startsWith("wasm-function") && !seen.has(n2)) { seen.add(n2); incl[n2] = (incl[n2] ?? 0) + dt; } }
});
console.log("under", rootIdx, (tot / 1000).toFixed(0));
const mode = process.env.MODE === "incl" ? incl : self;
console.log(Object.entries(mode).sort((a, b) => b[1] - a[1]).slice(0, Number(topN ?? 25)).map(([k, t]) => `${(t / 1000).toFixed(0).padStart(5)} ${k.replace(/\D/g, "")}`).join("\n"));
