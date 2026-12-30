import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstatSync,readFileSync,renameSync,mkdtempSync,writeFileSync,rmSync } from "node:fs";
import { isAbsolute,join,relative,resolve,sep } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),root=process.cwd();
const hash=(body:Buffer|string)=>createHash("sha256").update(body).digest("hex");
const receiptBytes=readFileSync(join(generated,"native-template-receiver-plan-v2.json"));
assert.equal(hash(receiptBytes),"7d5e3cd81aa863faec4bc2594b9e7e4a047dd6f5d272def568a71eb0478c93f8");
const {version,scope,tools,changes,lock}=JSON.parse(receiptBytes.toString("utf8"));
assert.equal(version,1);
assert.equal(scope,"native-template-receiver-extraction");
for(const row of tools){
 assert.match(row.file,/^native-template-receiver-[a-z.-]+$/u);
 assert.equal(hash(readFileSync(join(import.meta.dirname,row.file))),row.sha256);
}
const {updates,plan}=await import("./native-template-receiver-overlay.ts");
assert.deepEqual(plan,changes);
assert.equal(updates.size,changes.length);
const anchor='name = "semio-s-artifact-stdio-ifc4x3-templates"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-async-macros",\n "semio-framework-value",\n "semio-s-artifact-stdio-ifc-4-model",\n "semio-s-artifact-stdio-ifc-4-mutations",\n';
const lockBody=readFileSync(lock.file,"utf8");
assert.equal(hash(lockBody),lock.sha256);
assert.equal(lockBody.split(anchor).length,2);
assert.deepEqual(lock.requiredOwnerUpdate,["semio-framework-job","semio-s-artifact-stdio-ifc-details-wire"]);
const lockAfter=lockBody.replace(anchor,anchor.replace(' "semio-framework-value",',' "semio-framework-job",\n "semio-framework-value",')+' "semio-s-artifact-stdio-ifc-details-wire",\n');
const items=[...changes.map((row:{file:string;before:string;after:string;bytes:number})=>{
 const next=updates.get(resolve(row.file));
 assert.ok(next !== undefined);
 assert.equal(hash(next),row.after);
 assert.equal(Buffer.byteLength(next),row.bytes);
 return {file:row.file,before:row.before,next};
}),{file:lock.file,before:lock.sha256,next:lockAfter}].map(item=>{
 const local=relative(root,resolve(item.file));
 assert.ok(!isAbsolute(local)&&!local.startsWith(".."+sep));
 assert.ok(resolve(local).length<=256);
 let path=root;
 for(const part of local.split(sep)){path=join(path,part);assert.ok(!lstatSync(path).isSymbolicLink());}
 const info=lstatSync(path),body=readFileSync(path);
 assert.ok(info.isFile());
 assert.equal(hash(body),item.before);
 return {...item,path,body,mode:info.mode};
});
const applied=process.argv[2]==="--apply";
assert.ok(process.argv[2]===undefined||applied);
if(applied){
 const stage=mkdtempSync(join(generated,"template-receiver-install-"));
 const done:number[]=[];
 try {
  for(const [index,item] of items.entries()){
   writeFileSync(join(stage,"next-"+index),item.next,{mode:item.mode});
   writeFileSync(join(stage,"before-"+index),item.body,{mode:item.mode});
  }
  for(const [index,item] of items.entries()){
   assert.equal(hash(readFileSync(item.path)),item.before);
   renameSync(join(stage,"next-"+index),item.path);
   done.push(index);
  }
 } catch(error) {
  for(const index of done.reverse()) renameSync(join(stage,"before-"+index),items[index]!.path);
  throw error;
 } finally {rmSync(stage,{recursive:true,force:true});}
}
console.log(JSON.stringify({applied,lockSha256:hash(lockAfter),files:items.map(item=>item.file)}));
