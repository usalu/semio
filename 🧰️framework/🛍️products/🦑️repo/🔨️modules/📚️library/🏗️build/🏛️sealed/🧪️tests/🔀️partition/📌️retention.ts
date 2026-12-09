import {test,expect} from "bun:test";
import Ajv from "ajv/dist/2020";
import schema from "../../🔀️partition/🧬️schema/🔣️.json" with {type:"json"};
import retention from "../🧫️fixtures/📌️retention.json" with {type:"json"};
import {partitionGroupV1,partitionReferencesV1,acquirePartitionGroupV1,partitionUsableV1,readPartitionPinV1,releasePartitionPinV1,withPartitionRootsV1} from "../../🔀️partition/📌️retention/🟦️.ts";
import {sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1} from "../../🟦️.ts";
import {collectSealedStoreV1} from "../../📤️promotion/🟦️.ts";
import {mkdtempSync,rmSync,existsSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {fileURLToPath} from "node:url";
const pointer=(entry:string,digit:string)=>({version:1 as const,entry,digest:digit.repeat(64),loader:"f".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]});
test("a group authenticates its members and exposes every GC root",()=>{const door=pointer("door","a"),kernel=pointer("kernel","b"),group=partitionGroupV1(door,[kernel]);expect(new Ajv({strict:true}).validate(schema,group)).toBe(true);expect(partitionReferencesV1(group)).toEqual([{entry:"door",digest:door.digest,loader:door.loader},{entry:"kernel",digest:kernel.digest,loader:kernel.loader}]);expect(()=>partitionGroupV1(door,[kernel,kernel])).toThrow();});
test("the neutral retention cases retain current, previous and active reader roots",()=>{for(const row of retention.cases){const groups=[row.current,...row.previous,...row.readers].map(([door,kernel])=>partitionGroupV1(pointer(door!,"a"),[pointer(kernel!,"b")]));expect([...new Set(groups.flatMap(group=>partitionReferencesV1(group).map(value=>value.entry)))].sort()).toEqual(row.expected);}});
test("a failed promotion preserves the paired version and a live reader protects it through collection",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pair-")),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};
 const install=(name:string,label:string,shared:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({name,label}),loader="loader "+label,digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]},tree={files:[["shared",shared.repeat(64),"stamp"]],directories:[],listings:[],absent:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 try{const doorA=install("door","A","a"),kernelA=install("kernel","A","a"),old=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorA,[kernelA]),policy);expect(old.committed).toBe(true);const doorB=install("door","B","b"),blocked=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorB,[kernelA]),policy);expect(blocked.committed).toBe(false);expect(blocked.group.door.digest).toBe(doorA.digest);const kernelB=install("kernel","B","b"),next=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(doorB,[kernelB]),policy);expect(next.committed).toBe(true);expect(readPartitionPinV1(root,old.token,policy)?.door.digest).toBe(doorA.digest);collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),doorB,Date.now(),policy);expect(existsSync(sealedEntryOfV1(root,"door",policy).snapshot(doorA.digest))).toBe(true);expect(existsSync(sealedEntryOfV1(root,"door",policy).loader(doorA.loader))).toBe(true);expect(existsSync(sealedEntryOfV1(root,"kernel",policy).snapshot(kernelA.digest))).toBe(true);expect(withPartitionRootsV1(root,policy,roots=>roots.some(row=>row.digest===doorA.digest))).toBe(true);releasePartitionPinV1(root,old.token,policy);releasePartitionPinV1(root,blocked.token,policy);releasePartitionPinV1(root,next.token,policy);collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),doorB,Date.now(),policy);expect(existsSync(sealedEntryOfV1(root,"door",policy).snapshot(doorA.digest))).toBe(false);expect(existsSync(sealedEntryOfV1(root,"door",policy).loader(doorA.loader))).toBe(false);}finally{rmSync(root,{recursive:true,force:true});}
});
test("a receiving process independently retains the handed-off snapshot",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pair-child-")),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};
 const install=(name:string,label:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=name+label,loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 let child:ReturnType<typeof spawn>|undefined;try{const a=install("door","a"),b=install("kernel","a"),original=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(a,[b]),policy);child=spawn(process.execPath,[fileURLToPath(new URL("./📌️child.ts",import.meta.url)),root,original.token],{stdio:["pipe","pipe","inherit"]});const [bytes]=await once(child.stdout!,"data"),token=String(bytes).trim();expect(token).toBeTruthy();releasePartitionPinV1(root,original.token,policy);const nextDoor=install("door","b"),nextKernel=install("kernel","b"),next=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(nextDoor,[nextKernel]),policy);releasePartitionPinV1(root,next.token,policy);collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),nextDoor,Date.now(),policy);expect(existsSync(sealedEntryOfV1(root,"door",policy).snapshot(a.digest))).toBe(true);const exited=once(child,"exit");child.kill();await exited;collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),nextDoor,Date.now(),policy);expect(existsSync(sealedEntryOfV1(root,"door",policy).snapshot(a.digest))).toBe(false);}finally{child?.kill();rmSync(root,{recursive:true,force:true});}
},30000);
test("a door and a kernel captured from different states of the moving tree are not one usable group until both are captured from the same state",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pair-moving-")),policy={...sealedPolicyV1,quietMilliseconds:0,keepPrevious:0};
 const install=(name:string,label:string,shared:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=name+label,loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[["shared",shared.repeat(64),"stamp"]],directories:[],listings:[],absent:[]}}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 try{const door=install("door","a","a"),kernelNew=install("kernel","b","b");expect(partitionUsableV1(root,partitionGroupV1(door,[kernelNew]),policy)).toBe(false);const doorNew=install("door","b","b");expect(partitionUsableV1(root,partitionGroupV1(doorNew,[kernelNew]),policy)).toBe(true);}finally{rmSync(root,{recursive:true,force:true});}
});
import lease from "../🧫️fixtures/📌️lease.json" with {type:"json"};
import {partitionGroupDigestV1,repinPartitionGroupV1} from "../../🔀️partition/📌️retention/🟦️.ts";
const leaseWorld=(prefix:string)=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),prefix)),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};
 const install=(name:string,label:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=name+label,loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 const collect=(door:ReturnType<typeof install>)=>collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),door,Date.now(),policy);
 return {root,policy,install,collect,snapshot:(value:ReturnType<typeof install>)=>existsSync(sealedEntryOfV1(root,value.entry,policy).snapshot(value.digest))};
};
test("a pin is a lease held by every live process that inherited it and an orphan is reclaimed",async()=>{
 for(const row of lease.cases){
  const world=leaseWorld("lease-"),{root,policy}=world;let child:ReturnType<typeof spawn>|undefined;
  try{
   const a=world.install("door","a"),b=world.install("kernel","a"),original=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(a,[b]),policy);
   child=spawn(process.execPath,[fileURLToPath(new URL("./📌️child.ts",import.meta.url)),root,original.token],{stdio:["pipe","pipe","inherit"]});
   const [bytes]=await once(child.stdout!,"data"),token=String(bytes).trim();
   releasePartitionPinV1(root,original.token,policy);
   if(row.owner==="killed"){const exited=once(child,"exit");child.kill("SIGKILL");await exited;}
   const nextDoor=world.install("door","b"),nextKernel=world.install("kernel","b"),next=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(nextDoor,[nextKernel]),policy);
   releasePartitionPinV1(root,next.token,policy);
   for(let pass=0;pass<row.collections;pass++)world.collect(nextDoor);
   expect(readPartitionPinV1(root,token,policy)!==undefined,row.name).toBe(row.pinReadable);
   expect(world.snapshot(a),row.name).toBe(row.snapshotRetained);
   expect(world.snapshot(b),row.name).toBe(row.snapshotRetained);
  }finally{child?.kill();rmSync(root,{recursive:true,force:true});}
 }
},60000);
test("a vanished pin is restored only to the exact group it named",()=>{
 for(const row of lease.restore){
  const world=leaseWorld("restore-"),{root,policy}=world;
  try{
   const a=world.install("door","a"),b=world.install("kernel","a"),group=partitionGroupV1(a,[b]),pinned=acquirePartitionGroupV1(root,"door",["kernel"],group,policy),digest=partitionGroupDigestV1(group);
   releasePartitionPinV1(root,pinned.token,policy);
   expect(readPartitionPinV1(root,pinned.token,policy)).toBeUndefined();
   if(row.rotatedOut){const c=world.install("door","b"),d=world.install("kernel","b"),next=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(c,[d]),policy);releasePartitionPinV1(root,next.token,policy);world.collect(c);}
   const restored=repinPartitionGroupV1(root,digest,policy);
   expect(restored!==undefined,row.name).toBe(row.restored);
   if(restored){expect(partitionGroupDigestV1(restored.group)).toBe(digest);expect(readPartitionPinV1(root,restored.token,policy)?.door.digest).toBe(a.digest);world.collect(world.install("door","a"));expect(world.snapshot(a)).toBe(true);releasePartitionPinV1(root,restored.token,policy);}
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
test("collection keeps the loader a pinned root names even when the receipt of its digest was rewritten with another loader",()=>{
 const world=leaseWorld("loader-root-"),{root,policy}=world;
 try{
  const a=world.install("door","a"),b=world.install("kernel","a"),pinned=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(a,[b]),policy),entry=sealedEntryOfV1(root,"door",policy);
  const other="loader other",otherHash=sealedHashV1(other);
  writeSealedFileV1(entry.loader(otherHash),other);
  const receipt=JSON.parse(readFileSync(entry.receipt(a.digest),"utf8"));writeSealedFileV1(entry.receipt(a.digest),JSON.stringify({...receipt,loader:otherHash}));
  world.collect(world.install("door","b"));
  expect(existsSync(entry.loader(a.loader))).toBe(true);
  expect(existsSync(entry.snapshot(a.digest))).toBe(true);
  releasePartitionPinV1(root,pinned.token,policy);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("a pin is never handed out after its owner ended, and the exact group is restored while its files remain",async()=>{
 const world=leaseWorld("dead-owner-"),{root,policy}=world;let child:ReturnType<typeof spawn>|undefined;
 try{
  const a=world.install("door","a"),b=world.install("kernel","a"),group=partitionGroupV1(a,[b]),original=acquirePartitionGroupV1(root,"door",["kernel"],group,policy);
  child=spawn(process.execPath,[fileURLToPath(new URL("./📌️child.ts",import.meta.url)),root,original.token],{stdio:["pipe","pipe","inherit"]});
  const [bytes]=await once(child.stdout!,"data"),token=String(bytes).trim();
  releasePartitionPinV1(root,original.token,policy);
  expect(readPartitionPinV1(root,token,policy)).toBeDefined();
  const exited=once(child,"exit");child.kill("SIGKILL");await exited;
  expect(readPartitionPinV1(root,token,policy)).toBeUndefined();
  const restored=repinPartitionGroupV1(root,partitionGroupDigestV1(group),policy);
  expect(restored?.group.door.digest).toBe(a.digest);
  expect(readPartitionPinV1(root,restored!.token,policy)).toBeDefined();
  releasePartitionPinV1(root,restored!.token,policy);
 }finally{child?.kill();rmSync(root,{recursive:true,force:true});}
},30000);
test("a nested command that needs another kernel than the inherited pin gets its own group of the same door, and both pins survive collection",()=>{
 const world=leaseWorld("nested-"),{root,policy}=world;
 try{
  const door=world.install("door","a"),capacity=world.install("capacity","a"),cargo=world.install("cargo","a");
  const outer=acquirePartitionGroupV1(root,"door",["capacity"],partitionGroupV1(door,[capacity]),policy);
  expect(outer.group.kernels.some(value=>value.entry==="cargo")).toBe(false);
  const inner=acquirePartitionGroupV1(root,"door",["cargo"],partitionGroupV1(door,[cargo]),policy);
  expect(inner.token).not.toBe(outer.token);expect(inner.group.door.digest).toBe(door.digest);expect(inner.group.kernels.map(value=>value.entry)).toEqual(["cargo"]);
  const later=world.install("door","b");world.install("capacity","b");world.install("cargo","b");
  world.collect(later);
  expect(readPartitionPinV1(root,outer.token,policy)?.kernels[0]?.entry).toBe("capacity");
  expect(readPartitionPinV1(root,inner.token,policy)?.kernels[0]?.entry).toBe("cargo");
  expect(world.snapshot(cargo)&&world.snapshot(capacity)&&world.snapshot(door)).toBe(true);
  releasePartitionPinV1(root,inner.token,policy);releasePartitionPinV1(root,outer.token,policy);
 }finally{rmSync(root,{recursive:true,force:true});}
});
