/** 🌊️ Contract: the long-lived upload worker never holds a binary output in memory. It streams every binary blob of a unit from its file (a `Blob`), holds only the dep-info and the compiler streams (their paths become tokens), and its array buffers grow by less than the fixture's bound while it uploads units of tens of megabytes; the bytes it streams are the bytes the manifest names. The residency rule equals the independent Python oracle.
 * @see ../../🟦️.ts
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {appendFileSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishUnitV1} from "../../../../💾️store/🟦️.ts";
import {type FleetClientV1,type FleetVerdictV1} from "../../../📡️client/🟦️.ts";
import {decodeActionResultV1,parseRemoteUnitV1,type UploadBlobV1} from "../../../📦️wire/🟦️.ts";
import {uploadUnitV1,type SpoolJobV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const base=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||realpathSync(tmpdir()),"up-streamed-")));
afterAll(()=>{if(!process.env.SEMIO_TEST_KEEP)rmSync(base,{recursive:true,force:true});});
const MB=1048576,platform={version:1,os:"darwin",arch:"arm64",host:"h",rustc:"3".repeat(64),toolchain:"",linker:"",cpu:""} as const;
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

/** 📡️ A fleet cache that keeps nothing but what it was handed: the kind and digest of every blob (a streamed blob is read chunk by chunk, as a socket would) and the array buffers of the process at the moment each blob arrives. */
function recordingClient(){
 const blobs:{hash:string;streamed:boolean;bytes:Uint8Array|undefined;digest:string}[]=[],arrayBuffers:number[]=[],results:Uint8Array[]=[];
 const storeBlob=async(hash:string,blob:UploadBlobV1):Promise<FleetVerdictV1>=>{
  arrayBuffers.push(process.memoryUsage().arrayBuffers);
  if(blob instanceof Uint8Array){blobs.push({hash,streamed:false,bytes:blob,digest:sha(blob)});return "stored";}
  const digest=createHash("sha256");for await(const chunk of blob.stream())digest.update(chunk);
  blobs.push({hash,streamed:true,bytes:undefined,digest:digest.digest("hex")});return "stored";
 };
 const client={settings:{upload:true},usable:()=>true,state:()=>"ok",hasBlob:async()=>false,storeBlob,putBlob:async(hash:string,blob:UploadBlobV1)=>await storeBlob(hash,blob)==="stored",storeResult:async(_key:string,bytes:Uint8Array)=>{results.push(bytes);return "stored";},renew:async()=>"granted",release:async()=>{}} as unknown as FleetClientV1;
 return {client,blobs,arrayBuffers,results};
}

const oracle=():readonly {streamed:string[];resident:string[]}[]=>{
 const python=Bun.which("python3")??Bun.which("python");expect(python).toBeTruthy();
 const run=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);
};

for(const [index,row] of fixture.cases.entries())test(`${row.crate}: binary outputs are streamed from disk, only the dep-info and streams are held, array buffers grow by less than ${fixture.boundMegabytes} MB`,async()=>{
 const root=join(base,row.crate),out=join(root,"out"),cas=join(root,"cas"),previous=process.env.SEMIO_CAS_ROOT;mkdirSync(out,{recursive:true});
 process.env.SEMIO_CAS_ROOT=cas;
 try{
  const paths=row.outputs.map(output=>{
   const path=join(out,output.name);
   if(output.kind==="dep-info")writeFileSync(path,`${path}: ${join(out,"lib.rs")}\n`);
   else{writeFileSync(path,"");for(let chunk=0;chunk<(output.megabytes??0);chunk++)appendFileSync(path,randomBytes(MB));}
   return path;
  });
  const localKey=randomBytes(32).toString("hex");
  expect(publishUnitV1(root,{key:localKey,crate:row.crate,cwd:out,outDir:out,laneRoot:undefined,outputs:paths,stdout:"",stderr:"",stampDirectory:undefined})).toBeDefined();
  const job:SpoolJobV1={version:1,key:randomBytes(32).toString("hex"),localKey,slot:"2".repeat(64),crate:row.crate,cwd:out,workspace:null,laneRoot:null,owner:"t:1:aa",claimed:false,costMs:1,platform,queuedMs:Date.now()};
  const {client,blobs,arrayBuffers,results}=recordingClient();
  Bun.gc(true);const before=process.memoryUsage().arrayBuffers;
  expect(await uploadUnitV1(client,root,job,{SEMIO_CAS_ROOT:cas})).toBe(true);
  expect(Math.max(...arrayBuffers)-before,"array buffers held while the unit uploads").toBeLessThan(fixture.boundMegabytes*MB);
  for(const blob of blobs)expect(blob.digest,"every blob is the bytes of its address").toBe(blob.hash);
  const manifest=parseRemoteUnitV1(blobs.find(blob=>{try{return blob.bytes!==undefined&&parseRemoteUnitV1(blob.bytes,job)!==undefined;}catch{return false;}})!.bytes!,job);
  const named=(streamed:boolean)=>manifest.outputs.filter(output=>blobs.find(blob=>blob.hash===output.sha256)!.streamed===streamed).map(output=>output.name).sort();
  expect({streamed:named(true),resident:named(false)}).toEqual(oracle()[index]!);
  const files=decodeActionResultV1(results[0]!).files;
  for(const output of manifest.outputs)expect(files.find(file=>file.path==="out/"+output.name)!.digest,"the action result names every output with its size, streamed or not").toEqual({hash:output.sha256,size:output.bytes});
  expect(manifest.outputs.filter(output=>output.name.endsWith(".rlib")||output.name.endsWith(".rmeta")).map(output=>output.bytes).sort((left,right)=>left-right)).toEqual(row.outputs.filter(output=>output.kind==="binary").map(output=>output.megabytes!*MB).sort((left,right)=>left-right));
 }finally{if(previous===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=previous;}
},60000);
