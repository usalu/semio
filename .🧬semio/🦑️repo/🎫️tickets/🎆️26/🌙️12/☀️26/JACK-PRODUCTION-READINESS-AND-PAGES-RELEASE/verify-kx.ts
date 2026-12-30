import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,readdir} from "node:fs/promises";
import {join} from "node:path";
const gen=join(import.meta.dirname,"🗑️generated"),hash=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex"),read=async(p:string)=>await readFile(p);
async function files(dir:string,prefix=""):Promise<string[]>{const result:string[]=[];for(const e of await readdir(join(dir,prefix),{withFileTypes:true})){const p=join(prefix,e.name);if(e.isDirectory())result.push(...await files(dir,p));else if(e.isFile())result.push(p);}return result}
const names=["jx","ka"] as const,ka=JSON.parse((await read(join(gen,"ka/stage.json"))).toString()),kx=JSON.parse((await read(join(gen,"kx/stage.json"))).toString()),all=new Set<string>();
let missing=0,unchanged=0;for(const name of names)for(const p of await files(join(gen,name,"tree"))){assert.ok(!all.has(p));all.add(p);const bytes=await read(join(gen,name,"tree",p));assert.equal(hash(await read(join(gen,"kx/tree",p))),hash(bytes));if(name==="ka"){try{const live=await read(p);assert.ok(p in ka.bases);assert.equal(hash(live),ka.bases[p]);assert.equal(hash(live),hash(bytes),`Unexpected existing ka change: ${p}`);unchanged++}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e;assert.ok(!(p in ka.bases));missing++;}}}
assert.equal(missing,4);assert.equal(unchanged,1);assert.deepEqual((await files(join(gen,"kx/tree"))).sort(),[...all].sort());for(const [p,b] of Object.entries(kx.bases))assert.equal(hash(await read(p)),b);assert.equal(kx.deletes.length,3);console.log(JSON.stringify({files:all.size,missingKaWrites:missing,unchangedKaBase:unchanged,stage:hash(await read(join(gen,"kx/stage.json")))}));
