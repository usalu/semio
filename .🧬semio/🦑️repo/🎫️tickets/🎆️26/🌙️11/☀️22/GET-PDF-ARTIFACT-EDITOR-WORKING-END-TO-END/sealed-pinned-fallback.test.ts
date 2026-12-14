import {test,expect} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {runStoredGenerationV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs";
import {sealedEntryOfV1,sealedHashV1,sealedPolicyV1,writeSealedFileV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import {acquirePartitionGroupV1,partitionGroupDigestV1,partitionGroupV1,readPartitionPinV1,releasePartitionPinV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/📌️retention/🟦️.ts";
const rootDir=join(import.meta.dir,"🗑️generated");
test("fallback keeps the inherited group while current advances, and refuses forged authority",async()=>{
 const store=mkdtempSync(join(rootDir,"pinned-fallback-")),workspace=mkdtempSync(join(rootDir,"fallback-work-")),policy=sealedPolicyV1;
 const install=(entry:string,label:string)=>{const dir=sealedEntryOfV1(store,entry,policy),text=entry+label,loader="loader-"+label,digest=sealedHashV1(text),loaderHash=sealedHashV1(loader),pointer={version:1 as const,entry,digest,loader:loaderHash,bytes:Buffer.byteLength(text),files:1,promotedAtMs:label==="old"?1:2,previous:[]};writeSealedFileV1(dir.snapshot(digest),text);writeSealedFileV1(dir.loader(loaderHash),loader);writeSealedFileV1(dir.receipt(digest),JSON.stringify({version:1,entry,digest,loader:loaderHash,createdAtMs:1,changes:{previous:null,added:1,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:0,loadMilliseconds:0},tree:{files:[],directories:[],listings:[],absent:[]}}));writeSealedFileV1(dir.pointer,JSON.stringify(pointer));return pointer;};
 try{
  const door=install("door","old"),kernel=install("kernel","old"),group=partitionGroupV1(door,[kernel]),original=acquirePartitionGroupV1(store,"door",["kernel"],group,policy),groupDigest=partitionGroupDigestV1(group);
  const newer=install("door","new"),newKernel=install("kernel","new"),newPin=acquirePartitionGroupV1(store,"door",["kernel"],partitionGroupV1(newer,[newKernel]),policy);releasePartitionPinV1(store,newPin.token,policy);
  const pointerPath=sealedEntryOfV1(store,"door",policy).pointer,before=readFileSync(pointerPath,"utf8"),env={SEMIO_SEALED_PARTITION_PIN:original.token,SEMIO_SEALED_PARTITION_ROOT:store,SEMIO_SEALED_PARTITION_DIGEST:groupDigest,SEMIO_SEALED_DOOR_DIGEST:door.digest};let selected="",lease="";
  const call=(environment:Record<string,string>)=>runStoredGenerationV1({root:workspace,argv:[],environment,error:Error("broken"),doorEntry:"door",cacheDirectory:policy.cacheDirectory,say:()=>{},spawnDoor:async({generation,environment}:any)=>{selected=generation.digest;lease=environment.SEMIO_SEALED_PARTITION_PIN;expect(readPartitionPinV1(store,lease)).toBeDefined();return 0;}});
  expect(await call(env)).toBe(0);expect(selected).toBe(door.digest);expect(readPartitionPinV1(store,lease)).toBeUndefined();
  expect(await call({SEMIO_SEALED_PARTITION_PIN:original.token,SEMIO_SEALED_PARTITION_ROOT:store})).toBe(0);expect(selected).toBe(door.digest);expect(readFileSync(pointerPath,"utf8")).toBe(before);
  selected="";expect(await call({...env,SEMIO_SEALED_DOOR_DIGEST:newer.digest})).toBe(75);expect(selected).toBe("");
  releasePartitionPinV1(store,original.token,policy);
  selected="";expect(await call({SEMIO_SEALED_PARTITION_PIN:original.token,SEMIO_SEALED_PARTITION_ROOT:store})).toBe(75);expect(selected).toBe("");
  expect(await call(env)).toBe(0);expect(selected).toBe(door.digest);
  selected="";expect(await call({...env,SEMIO_SEALED_PARTITION_DIGEST:"0".repeat(64)})).toBe(75);expect(selected).toBe("");
  const standalone=await runStoredGenerationV1({root:store,argv:[],environment:{SEMIO_SEALED_DOOR_DIGEST:newer.digest},error:Error("broken"),doorEntry:"door",cacheDirectory:policy.cacheDirectory,say:()=>{},spawnDoor:async({generation}:any)=>{selected=generation.digest;return 0;}});expect(standalone).toBe(0);expect(selected).toBe(newer.digest);
  selected="";expect(await runStoredGenerationV1({root:store,argv:[],environment:{SEMIO_SEALED_DOOR_DIGEST:door.digest},error:Error("broken"),doorEntry:"door",cacheDirectory:policy.cacheDirectory,say:()=>{},spawnDoor:async()=>{selected="bad";return 0;}})).toBe(75);expect(selected).toBe("");
  expect(await call({SEMIO_SEALED_PARTITION_ROOT:store,SEMIO_SEALED_PARTITION_DIGEST:groupDigest})).toBe(75);
 }finally{rmSync(store,{recursive:true,force:true});rmSync(workspace,{recursive:true,force:true});}
});
