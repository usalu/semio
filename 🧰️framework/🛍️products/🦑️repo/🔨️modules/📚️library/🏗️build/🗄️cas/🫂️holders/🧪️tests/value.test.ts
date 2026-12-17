import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,rm,utimes,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {createTestScratchDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {collectCasV1} from "../../🧹️collector/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {readCasHeldV1,registerCasHolderSyncV1} from "../🟦️.ts";
import unitSchema from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};

import {expect,test} from "bun:test";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {planCasHolderEvictionV1} from "../🧮️plan.ts";
import fixture from "./value.json" with {type:"json"};
import schema from "./value.schema.json" with {type:"json"};

test("holder selection preserves reclamation while retaining expensive units in one age cohort",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const oracle=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./value.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout);
 for(const [index,row] of fixture.cases.entries()){
  expect(expected[index],row.name).toEqual(row.expected);
  const plan=planCasHolderEvictionV1(row.entries,new Map(Object.entries(row.blobs)),row.need,new Map(Object.entries(row.floors)),new Set(row.pinned),row.window);
  expect({...plan,digests:[...plan.digests].sort()},row.name).toEqual(row.expected);
 }
});

test("capacity collection uses measured receipt provenance without changing its byte target",async()=>{
 const scratch=createTestScratchDirectoryV1("cas-holder-value"),root=join(scratch,"cas"),cache=join(scratch,"unit-cache");
 const index=join(cache,unitSchema.definitions.Policy.const.layout.entries);
 const size=1048576,now=2000000;
 const policy={...CAS_POLICY_V1,capBytes:2*size-1,holderProtectedShare:0,areas:[]};
 const hash=(source:Buffer|string)=>createHash("sha256").update(source).digest("hex");
 const exists=(path:string)=>lstat(path).then(()=>true,error=>{if(error.code==="ENOENT")return false;throw error;});
 const write=async(name:string,cost:number,access:number)=>{
  const bytes=Buffer.alloc(size,access%251),digest=hash(bytes),key=hash(name);
  const object=join(root,"v1","o",digest.slice(0,2),digest.slice(2)),file=join(index,key.slice(0,2),key,"000000000000001-aaaaaa.json");
  await mkdir(dirname(object),{recursive:true});
  await mkdir(dirname(file),{recursive:true});
  await writeFile(object,bytes);
  await utimes(object,new Date(access),new Date(access));
  await writeFile(file,JSON.stringify({version:1,key,crate:name,dependencies:[],environment:[],
   outputs:[{name:"lib.rlib",sha256:digest,bytes:size,executable:false}],stderr:null,stdout:null,createdMs:access,
   provenance:{peakRssBytes:0,userMs:cost,sysMs:0,wallMs:cost,rmetaOffsetMs:null}}));
  return {file,object,cost};
 };
 try{
  const costly=await write("costly",900,1000010),cheap=await write("cheap",20,1000020);
  registerCasHolderSyncV1(root,policy,{kind:"unit-cache",root:cache,indexes:[{directory:index,references:["outputs.*.sha256","stdout","stderr"]}],evictionLog:join(cache,"evictions.jsonl")},now);
  const held=await readCasHeldV1(root,now);
  for(const candidate of [costly,cheap])expect(held.entries.find(row=>row.file===candidate.file)?.rebuildMs).toBe(candidate.cost);
  const before=await readFile(cheap.file,"utf8"),record=JSON.parse(before);
  for(const incompatible of [{...record,session:true},{...record,provenance:{...record.provenance,wallMs:"20"}}]){
   await writeFile(cheap.file,JSON.stringify(incompatible));
   expect((await readCasHeldV1(root,now)).entries.find(row=>row.file===cheap.file)?.rebuildMs).toBeUndefined();
  }
  await writeFile(cheap.file,before);
  const planned=await collectCasV1({root,policy,now:()=>now,dryRun:true});
  expect(planned.holders).toMatchObject({evictedEntries:1,evictedBlobs:1,freedBytes:size});
  expect(await exists(cheap.file)).toBe(true);
  const result=await collectCasV1({root,policy,now:()=>now});
  expect(result.holders).toMatchObject({evictedEntries:1,evictedBlobs:1,freedBytes:size});
  expect(await exists(cheap.file)).toBe(false);
  expect(await exists(cheap.object)).toBe(false);
  expect(await exists(costly.file)).toBe(true);
  expect(await exists(costly.object)).toBe(true);
 }finally{await rm(scratch,{recursive:true,force:true});}
});

