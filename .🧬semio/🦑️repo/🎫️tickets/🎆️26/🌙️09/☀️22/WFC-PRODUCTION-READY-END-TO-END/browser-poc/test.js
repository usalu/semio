import fs from "node:fs";
import assert from "node:assert/strict";
import "./solver.js";
const cases = JSON.parse(fs.readFileSync(new URL("./cases.json",import.meta.url), "utf8")).cases;
for (const c of cases) {
  const valid = a => a.every((t,i) => (c.pins[i] === undefined || c.pins[i] === t) && (i % c.width === c.width - 1 || c.tiles[t].edges[1] === c.tiles[a[i+1]].edges[3]) && (i + c.width >= a.length || c.tiles[t].edges[2] === c.tiles[a[i+c.width]].edges[0]));
  const brute = [];
  function enumerate(a) { if (a.length === c.width*c.height) { if (valid(a)) brute.push(a.slice()); return; } for (let i=0;i<c.tiles.length;i++) enumerate([...a,i]); }
  enumerate([]);
  assert.deepEqual(brute, c.solutions, c.name + " independent enumeration");
  function run(seed) { const s = WfcPoc.create(c,c.width,c.height,c.pins,seed); let r; do { r=s.step(2); } while (r.status === "running"); return r; }
  const r = run(42); assert.deepEqual(r,run(42),c.name + " deterministic");
  assert.equal(r.status, brute.length ? "solved" : "contradiction",c.name);
  if (brute.length) { const a = r.domains.map(x => Math.log2(x)); assert.ok(valid(a),c.name + " valid"); }
}
console.log("Neutral cases, exhaustive independent enumeration and deterministic replay passed.");
