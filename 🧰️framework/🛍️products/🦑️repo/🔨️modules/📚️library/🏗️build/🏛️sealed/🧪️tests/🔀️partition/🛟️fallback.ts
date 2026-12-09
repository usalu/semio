import {test,expect} from "bun:test";
import {partitionGroupV1,acquirePartitionGroupV1,releasePartitionPinV1} from "../../🔀️partition/📌️retention/🟦️.ts";
import {sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1} from "../../🟦️.ts";
import {mkdtempSync,rmSync,writeFileSync,readdirSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const world=()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fallback-")),policy={...sealedPolicyV1,quietMilliseconds:0};
 const install=(name:string,label:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({name,label}),loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:Number(label.charCodeAt(0)),previous:[]},tree={files:[["shared","a".repeat(64),"stamp"]],directories:[],listings:[],absent:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 return {root,policy,install};
};
test("a command whose kernel set has no sealed group yet and whose promotion failed runs the last coherent group that covers its kernels",()=>{
 const{root,policy,install}=world();
 try{
  const door=install("door","a"),one=install("one","a"),two=install("two","a"),old=acquirePartitionGroupV1(root,"door",["one","two"],partitionGroupV1(door,[one,two]),policy);
  expect(old.committed).toBe(true);releasePartitionPinV1(root,old.token,policy);
  const covered=acquirePartitionGroupV1(root,"door",["one"],undefined,policy);
  expect(covered.committed).toBe(false);expect(covered.missing).toEqual([]);expect(covered.group.kernels.map(value=>value.entry)).toEqual(["one","two"]);releasePartitionPinV1(root,covered.token,policy);
  const degraded=acquirePartitionGroupV1(root,"door",["one","two","three"],undefined,policy);
  expect(degraded.committed).toBe(false);expect(degraded.missing).toEqual(["three"]);expect(degraded.group.door.digest).toBe(door.digest);
  expect(()=>acquirePartitionGroupV1(root,"another",["one"],undefined,policy)).toThrow("no-coherent-authenticated-partition-group-is-available");
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("an earlier group is the fallback when the current group of the same kernels no longer loads",()=>{
 const{root,policy,install}=world();
 try{
  const doorA=install("door","a"),kernelA=install("kernel","a"),first=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorA,[kernelA]),policy);
  releasePartitionPinV1(root,first.token,policy);
  const doorB=install("door","b"),kernelB=install("kernel","b"),second=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorB,[kernelB]),policy);
  releasePartitionPinV1(root,second.token,policy);
  writeSealedFileV1(sealedEntryOfV1(root,"door",policy).snapshot(doorB.digest),"");
  const kept=acquirePartitionGroupV1(root,"door",["kernel"],undefined,policy);
  expect(kept.group.door.digest).toBe(doorA.digest);expect(kept.committed).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a partition store a crash left zero-length is set aside and rebuilt instead of trusted",()=>{
 const{root,policy,install}=world();
 try{
  const door=install("door","a"),kernel=install("kernel","a"),first=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(door,[kernel]),policy);
  releasePartitionPinV1(root,first.token,policy);
  const directory=join(root,...policy.cacheDirectory.split("/"));writeFileSync(join(directory,"partition.sqlite"),"garbage that is not a database ".repeat(40));
  const rebuilt=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(door,[kernel]),policy);
  expect(rebuilt.committed).toBe(true);expect(readdirSync(directory).some(name=>name.startsWith("partition.sqlite.corrupt-"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
