import{expect,test}from"bun:test";
import{existsSync,mkdtempSync,rmSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import storeFixture from"./🗺️pin-store.json"with{type:"json"};
import{tmpdir}from"node:os";
import{join}from"node:path";
import{acquirePartitionGroupV1,adoptPartitionPinV1,partitionGroupV1,partitionRootOfV1,partitionRootVariableV1,readPartitionPinV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1}from"../../🟦️.ts";
import{collectSealedStoreV1}from"../../📤️promotion/🟦️.ts";
import{repositoryCommandKernelKeyV1,repositoryCommandKernelV1}from"../../../⌨️command/🧭️selection/🟦️.ts";
import{holdInheritedPartitionPinV1,partitionEntryKeysV1,partitionPinPortsV1,pinnedCommandEnvironmentV1,resolvePartitionPinV1}from"../🟦️.ts";

test("a command that inherited a pin holds a lease of its own, so the snapshots it runs from outlive the process that pinned them",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"hold-")),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};
 const install=(name:string,label:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({version:1,root,entry:name,files:[{label}]}),loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 try{
  const door=install("door","a"),kernel=install("kernel","a"),original=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(door,[kernel]),policy),environment={SEMIO_SEALED_PARTITION_PIN:original.token};
  const resolution=holdInheritedPartitionPinV1(root,environment,resolvePartitionPinV1(environment,partitionPinPortsV1(root,policy)),policy);
  expect("refusal"in resolution).toBe(false);if("refusal"in resolution)return;
  expect(resolution.route).toBe("inherited");expect(resolution.lease).toBeDefined();expect(resolution.lease).not.toBe(original.token);
  expect(pinnedCommandEnvironmentV1(environment,resolution,root).SEMIO_SEALED_PARTITION_PIN).toBe(resolution.lease);
  releasePartitionPinV1(root,original.token,policy);
  const nextDoor=install("door","b"),next=acquirePartitionGroupV1(root,"door",["kernel"],partitionGroupV1(nextDoor,[install("kernel","b")]),policy);releasePartitionPinV1(root,next.token,policy);
  collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),nextDoor,Date.now(),policy);
  expect(readPartitionPinV1(root,resolution.lease!,policy)).toEqual(resolution.group);
  for(const value of[door,kernel])expect(existsSync(sealedEntryOfV1(root,value.entry,policy).snapshot(value.digest)),value.entry).toBe(true);
  releasePartitionPinV1(root,resolution.lease!,policy);
  collectSealedStoreV1(root,sealedEntryOfV1(root,"door",policy),nextDoor,Date.now(),policy);
  expect(existsSync(sealedEntryOfV1(root,"door",policy).snapshot(door.digest))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("an inherited pin that vanished before the command could hold it is refused as lost, never replaced",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"hold-lost-")),policy={...sealedPolicyV1};
 try{
  const group=partitionGroupV1({version:1,entry:"door",digest:"a".repeat(64),loader:"f".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]},[{version:1,entry:"kernel",digest:"b".repeat(64),loader:"f".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]}]);
  expect(holdInheritedPartitionPinV1(root,{SEMIO_SEALED_PARTITION_PIN:"gone"},{route:"inherited",group},policy)).toEqual({refusal:"pinLost"});
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("the kernel key the invocation looks up is one the front door pins, from whichever directory the run starts",()=>{
 const pinned=new Set(partitionEntryKeysV1().kernels),cwd=process.cwd();
 try{
  for(const directory of[cwd,tmpdir()]){
   process.chdir(directory);
   for(const args of[["cargo","--","metadata"],["run","x:y"],["test"]]){const key=repositoryCommandKernelKeyV1(repositoryCommandKernelV1(args,{}).entry);expect(key.startsWith(".."),key).toBe(false);expect(pinned.has(key),args.join(" ")+" "+key).toBe(true);}
  }
 }finally{process.chdir(cwd);}
});

test("a pin is resolved in the store that holds it, also by a command that works for another checkout and long after its sender released it",()=>{
 for(const row of storeFixture.cases)expect(partitionRootOfV1(row.fallback,row.variable===null?{}:{[partitionRootVariableV1]:row.variable}),row.name).toBe(row.expected);
 const live=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pin-live-")),snapshot=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pin-snapshot-")),policy={...sealedPolicyV1,quietMilliseconds:0,maximumBytes:1,keepPrevious:0};
 const install=(root:string,name:string)=>{const entry=sealedEntryOfV1(root,name,policy),text=JSON.stringify({version:1,root,entry:name,files:[{label:"a"}]}),loader="loader",digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),value={version:1 as const,entry:name,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:1,previous:[]};writeSealedFileV1(entry.snapshot(digest),text);writeSealedFileV1(entry.loader(loaderHash),loader);writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:name,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));writeSealedFileV1(entry.pointer,JSON.stringify(value));return value;};
 try{
  const door=install(snapshot,"door"),kernel=install(snapshot,"kernel"),sender=acquirePartitionGroupV1(snapshot,"door",["kernel"],partitionGroupV1(door,[kernel]),policy),environment={SEMIO_SEALED_PARTITION_PIN:sender.token,[partitionRootVariableV1]:snapshot};
  const wrong=resolvePartitionPinV1(environment,partitionPinPortsV1(live,policy));expect("refusal"in wrong?wrong.refusal:wrong.route).toBe("pinLost");
  const store=partitionRootOfV1(live,environment),child=holdInheritedPartitionPinV1(store,environment,resolvePartitionPinV1(environment,partitionPinPortsV1(store,policy)),policy);
  expect("refusal"in child).toBe(false);if("refusal"in child)return;
  releasePartitionPinV1(snapshot,sender.token,policy);
  const late=adoptPartitionPinV1(snapshot,child.lease!,policy);
  collectSealedStoreV1(snapshot,sealedEntryOfV1(snapshot,"door",policy),door,Date.now(),policy);
  expect(readPartitionPinV1(snapshot,late,policy)).toEqual(child.group);
  for(const value of[door,kernel])expect(existsSync(sealedEntryOfV1(snapshot,value.entry,policy).snapshot(value.digest)),value.entry).toBe(true);
 }finally{rmSync(live,{recursive:true,force:true});rmSync(snapshot,{recursive:true,force:true});}
});
test("an independent Python model of the pin store agrees with every vector",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🗺️pin-store.py",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});
