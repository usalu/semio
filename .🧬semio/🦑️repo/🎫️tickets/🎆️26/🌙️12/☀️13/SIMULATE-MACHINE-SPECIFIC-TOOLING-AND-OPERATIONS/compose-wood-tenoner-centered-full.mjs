import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const base=(await import("./compose-wood-tenoner-centered-archive.mjs")).plannedEdits;
const prefix=new Map(base.map(([p,,a])=>[p,a])),first=new Map(base.map(([p,b])=>[p,b]));
globalThis.tenonerCenteredPrefix=prefix;
for(const name of ["orthogonal-boundary","planner-owner","replay-boundary","replay-projection","boundary-law","text-test",...(Bun.argv.includes("--with-tenoner-editor")?["presentation","editor","interaction","preview"]:[]),...(Bun.argv.includes("--with-tenoner-law")?["editor-law"]:[])]){
 const {plannedEdits}=await import("./stage-tenoner-"+name+".mjs");
 for(const [p,b,a] of plannedEdits){assert(Buffer.byteLength(resolve(p))<=256,p);if(prefix.has(p))assert.deepEqual(prefix.get(p),b,name+": "+p);else first.set(p,b);prefix.set(p,a);}
}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);
for(const [p,b] of plannedEdits){const live=await readFile(p,Buffer.isBuffer(b)?undefined:"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e;});assert.deepEqual(live,b,p+" changed");}
assert(!Bun.argv.includes("--apply"));
console.log("Tenoner exact candidate dry-composed "+plannedEdits.length+" guarded paths.");
