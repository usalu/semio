import assert from "node:assert/strict";
const base=(await import("./compose-power-trowel-float-schema.mjs")).plannedEdits;
const prefix=new Map(base.map(([p,,a])=>[p,a]));const first=new Map(base.map(([p,b])=>[p,b]));globalThis.powerTrowelPrefix=prefix;
for(const name of ["presentation","preview"]){const {plannedEdits}=await import("./stage-power-trowel-float-"+name+".mjs");for(const [p,b,a] of plannedEdits){if(prefix.has(p))assert.deepEqual(prefix.get(p),b,p);else first.set(p,b);prefix.set(p,a)}}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);
assert(!Bun.argv.includes("--apply"));console.log("Power Trowel presentation and ghost dry-composed across "+plannedEdits.length+" guarded paths.");
