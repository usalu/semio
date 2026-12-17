import assert from "node:assert/strict";
Bun.argv.push("--with-floor-joint","--with-grinder","--with-editor");
const base=(await import("./compose-wood-dowel-jig-mating-archive.mjs")).plannedEdits;
const prefix=new Map(base.map(([p,,a])=>[p,a])),first=new Map(base.map(([p,b])=>[p,b]));globalThis.dowelJigPrefix=prefix;
for(const name of ["dowel-flat-bore-kernel","dowel-flat-bore-law","dowel-pair-boundary","dowel-pair-law","dowel-planning-owner","dowel-coupled-replay","dowel-coupled-replay-law","dowel-mutation-guards"]){let layer=(await import("./stage-"+name+".mjs")).plannedEdits;for(const[p,b,a]of layer){if(prefix.has(p))assert.deepEqual(prefix.get(p),b,name+" "+p);else first.set(p,b);prefix.set(p,a)}}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);console.log("Full Dowel joint candidate composed across "+plannedEdits.length+" guarded paths.");
