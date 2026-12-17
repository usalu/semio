import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const base=(await import("./compose-stud-welder-axial-schema.mjs")).plannedEdits;
const prefix=new Map(base.map(([p,,a])=>[p,a]));
const first=new Map(base.map(([p,b])=>[p,b]));
globalThis.powerTrowelPrefix=prefix;
for(const name of ["records","wire","catalogue","flow"]){
 const result=await import("./stage-power-trowel-float-"+name+".mjs");
 for(const [p,b,a] of result.plannedEdits){
  assert(Buffer.byteLength(resolve(p))<=256,p);
  if(prefix.has(p)) assert.deepEqual(prefix.get(p),b,name+": "+p); else first.set(p,b);
  prefix.set(p,a);
 }
}
const fixture="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/power-trowel-float.json";
const existing=await readFile(fixture,"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e;});
assert.equal(existing,null,"fixture already exists; rebase required");
first.set(fixture,null);prefix.set(fixture,await readFile(new URL("./power-trowel-float.json",import.meta.url),"utf8"));
const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);
for(const [p,b] of plannedEdits){const live=await readFile(p,Buffer.isBuffer(b)?undefined:"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e;});assert.deepEqual(live,b,p+" changed during composition");}
assert(!Bun.argv.includes("--apply"));
console.log("Power Trowel dry-composed "+plannedEdits.length+" guarded paths with fixture; no files mounted.");
export {plannedEdits};
