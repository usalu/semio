import assert from "node:assert/strict";
Bun.argv.push("--with-floor-joint","--with-grinder");
const base=(await import("./compose-wood-dovetail-router-socket-archive.mjs")).plannedEdits;
const prefix=new Map(base.map(([p,,a])=>[p,a])),first=new Map(base.map(([p,b])=>[p,b]));globalThis.cncPeckPrefix=prefix;
for(const name of ["wire","records","catalogue","flow","semantic","sqlite"]){const layer=(await import("./stage-cnc-router-peck-bore-"+name+".mjs")).plannedEdits;for(const[p,b,a]of layer){if(prefix.has(p))assert.deepEqual(prefix.get(p),b,p);else first.set(p,b);prefix.set(p,a)}}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);assert(!Bun.argv.includes("--apply"));console.log("CNC peck archive staged over Dovetail: "+plannedEdits.length+" guarded paths.");
