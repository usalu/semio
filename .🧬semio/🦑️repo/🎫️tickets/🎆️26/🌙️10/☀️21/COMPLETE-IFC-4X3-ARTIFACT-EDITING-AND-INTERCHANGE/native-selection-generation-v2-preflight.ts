import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve,relative} from "node:path";
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),diff:typeof import("diff")=createRequire(import.meta.url)("diff"),dir=import.meta.dirname;
const planText=await readFile(resolve(dir,"native-selection-generation-v2-plan.json"),"utf8"),patch=await readFile(resolve(dir,"native-selection-generation-v2.patch"),"utf8");
assert.equal(sha(planText),"241f5af902f226d7756d79cca2600ea2985870af7bc073b4a1f4823350dc6308");assert.equal(sha(patch),"7b9822ce353e993a302fec591462aa8d2395b3e5c1c10689ccf00d36ec7cf009");
const plan=JSON.parse(planText),changes=new Map(plan.changes.map((row:any)=>[row.file,row]));assert.equal(plan.version,1);assert.equal(changes.size,5);
for(const part of diff.parsePatch(patch)){
 const name=part.oldFileName!.slice(2),file=resolve(name),row=changes.get(name) as any;assert.ok(row);assert.equal(part.oldFileName,"a/"+name);assert.equal(part.newFileName,"b/"+name);assert.equal(relative(process.cwd(),file),name);
 const source=await readFile(file,"utf8");assert.equal(sha(source),row.from,name);const after=diff.applyPatch(source,part);assert.equal(typeof after,"string");assert.equal(sha(after as string),row.to,name);assert.equal(Buffer.byteLength(after as string),row.bytes);changes.delete(name);
}
assert.equal(changes.size,0);console.log(JSON.stringify({checked:5,writes:0,patch:sha(patch),plan:sha(planText)}));
