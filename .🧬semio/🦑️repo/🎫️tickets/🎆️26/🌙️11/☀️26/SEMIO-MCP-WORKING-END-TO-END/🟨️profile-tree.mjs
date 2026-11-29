import { readFileSync } from "node:fs";
const p = JSON.parse(readFileSync(process.argv[2], "utf8"));
const root = process.argv[3];
const minPct = Number(process.argv[4] ?? 1);
const maxDepth = Number(process.argv[5] ?? 14);
const byId = new Map(p.nodes.map((n) => [n.id, n]));
const self = new Map();
p.samples.forEach((id, i) => self.set(id, (self.get(id) ?? 0) + p.timeDeltas[i]));
const incl = new Map();
const calc = (n) => { let t = self.get(n.id) ?? 0; for (const c of n.children ?? []) t += calc(byId.get(c)); incl.set(n.id, t); return t; };
calc(p.nodes[0]);
const label = (n) => n.callFrame.functionName || "(anon)";
const rootsNodes = p.nodes.filter((n) => label(n) === root);
const agg = new Map();
const merge = (nodes, path, depth, base) => {
  const byName = new Map();
  for (const n of nodes) for (const c of n.children ?? []) { const cn = byId.get(c); const k = label(cn); (byName.get(k) ?? byName.set(k, []).get(k)).push(cn); }
  const rows = [...byName].map(([k, ns]) => [k, ns, ns.reduce((a, n) => a + incl.get(n.id), 0), ns.reduce((a, n) => a + (self.get(n.id) ?? 0), 0)]).sort((a, b) => b[2] - a[2]);
  for (const [k, ns, t, s] of rows) { if (100 * t / base < minPct || depth >= maxDepth) continue; console.log(`${"  ".repeat(depth)}${(t / 1000).toFixed(0)}ms self ${(s / 1000).toFixed(0)} ${k}`); merge(ns, path, depth + 1, base); }
};
const base = rootsNodes.reduce((a, n) => a + incl.get(n.id), 0);
console.log("root", root, (base / 1000).toFixed(0), "ms, nodes", rootsNodes.length);
merge(rootsNodes, [], 0, base);
