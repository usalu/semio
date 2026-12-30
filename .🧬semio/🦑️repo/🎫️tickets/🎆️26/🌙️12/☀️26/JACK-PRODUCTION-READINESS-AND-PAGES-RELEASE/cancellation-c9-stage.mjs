import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";

const generated=join(import.meta.dirname,"🗑️generated"), from=join(generated,"c8"), out=join(generated,"c9");
const digest=(bytes)=>createHash("sha256").update(bytes).digest("hex");
const receipt=JSON.parse(await readFile(join(generated,"cancellation-c8-receipt.json"),"utf8"));
const meta=JSON.parse(await readFile(join(from,"stage.json"),"utf8"));
assert.equal(receipt.stage,"c8");
assert.deepEqual(meta.bases,receipt.live);
assert.deepEqual(meta.deletes,[]);
assert.equal(Object.keys(receipt.files).length,7);
assert.equal(Object.keys(meta.bases).length,4);
const lockPath="🧰️framework/Cargo.lock", lock=await readFile(lockPath);
assert.equal(digest(lock),"033c3985464a60bd9cc8e2616f8f492ad0e7e15e617ce7b8e21d400f571ff1ee");

const live={}, files={}, pending=new Map(), current=new Map();
for(const [path,sha] of Object.entries(receipt.files)){
 const rel=path.slice("tree/".length);
 assert.equal(path,"tree/"+rel);
 const staged=await readFile(join(from,path));
 assert.equal(digest(staged),sha,path);
 const prior=meta.bases[rel];
 let result=staged;
 if(prior){
  const before=await readFile(join(from,"base",prior)), now=await readFile(rel);
  assert.equal(digest(before),prior,rel);
  const a=before.toString("utf8").split("\n"),b=staged.toString("utf8").split("\n");
  let left=0,right=0;
  while(left<Math.min(a.length,b.length)&&a[left]===b[left])left++;
  while(right<Math.min(a.length,b.length)-left&&a[a.length-right-1]===b[b.length-right-1])right++;
  const start=Math.max(0,left-3),after=Math.max(0,right-3);
  const old=a.slice(start,a.length-after).join("\n"), updated=b.slice(start,b.length-after).join("\n");
  const present=now.toString("utf8");
  assert.equal(present.split(old).length,2,"overlapping live source: "+rel);
  result=Buffer.from(present.replace(old,()=>updated));
  live[rel]=digest(now);
  pending.set(join(out,"base",live[rel]),now);
  current.set(rel,live[rel]);
 }else{
  await assert.rejects(lstat(rel),{code:"ENOENT"});
  current.set(rel,null);
 }
 files[path]=digest(result);
 pending.set(join(out,path),result);
}
const verifyLive=async()=>{
 assert((await readFile(lockPath)).equals(lock),lockPath);
 for(const [path,sha] of current){
  if(sha===null)await assert.rejects(lstat(path),{code:"ENOENT"});
  else assert.equal(digest(await readFile(path)),sha,path);
 }
};
await verifyLive();
const encoded=JSON.stringify({version:1,id:"c9",lane:"agent",title:"Rebase exact Jack cancellation work on live job and incarnation owners",bases:live,deletes:[]},null,2)+"\n";
pending.set(join(out,"stage.json"),Buffer.from(encoded));
assert([...pending.keys()].every(path=>path.length<=256));
await mkdir(out);
try{
 for(const [path,bytes] of pending){
  await mkdir(dirname(path),{recursive:true});
  await writeFile(path,bytes,{flag:"wx"});
  assert((await readFile(path)).equals(bytes),relative(out,path));
 }
 await verifyLive();
 await writeFile(join(generated,"cancellation-c9-receipt.json"),JSON.stringify({
  stage:"c9",live,files,liveLock:{path:lockPath,sha256:digest(lock)},
 },null,2)+"\n",{flag:"wx"});
 console.log(JSON.stringify({stage:"c9",files:Object.keys(files).length,manifest:digest(Buffer.from(encoded)),lock:digest(lock)}));
}catch(error){await rm(out,{recursive:true,force:true});throw error;}
