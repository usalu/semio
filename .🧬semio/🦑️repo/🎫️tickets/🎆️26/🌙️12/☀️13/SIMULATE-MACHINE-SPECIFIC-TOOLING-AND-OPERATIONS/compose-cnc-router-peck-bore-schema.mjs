import assert from "node:assert/strict";
Bun.argv.push("--with-floor-joint","--with-grinder");
const base=(await import("./compose-wood-dovetail-router-socket-schema.mjs")).plannedEdits;
const prefix=new Map(base.map(([p,,a])=>[p,a])),first=new Map(base.map(([p,b])=>[p,b]));globalThis.cncPeckPrefix=prefix;
for(const name of ["wire","records"]){const layer=(await import("./stage-cnc-router-peck-bore-"+name+".mjs")).plannedEdits;for(const[p,b,a]of layer){if(prefix.has(p))assert.deepEqual(prefix.get(p),b,p);else first.set(p,b);prefix.set(p,a)}}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);console.log("CNC peck typed schema candidate guarded across "+plannedEdits.length+" paths.");
