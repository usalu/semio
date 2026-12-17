import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {drainUploadsV1,enqueueUploadV1} from "../🟦️.ts";
import {writeBuildRunV1} from "../../../💾️store/🟦️.ts";
import {FLEET_POLICY_V1} from "../../🪪️identity/🟦️.ts";
import vector from "./run-pins.json" with {type:"json"};
for(const state of vector.states)test("pending build-run output and streams are pinned in the CAS: "+state,async()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"runpins-")),root=join(base,"cache"),cas=join(base,"cas"),prior=process.env.SEMIO_CAS_ROOT,original=globalThis.fetch,stop=new AbortController();let pending:Promise<unknown>|undefined;
 const put=(text:string)=>{const bytes=Buffer.from(text),digest=createHash("sha256").update(bytes).digest("hex"),file=join(cas,"v1","o",digest.slice(0,2),digest.slice(2));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,bytes);return digest;};
 try{process.env.SEMIO_CAS_ROOT=cas;const output=put(vector.outputs["run-output.txt"]),stdout=put(vector.stdout),stderr=put(vector.stderr),key="b".repeat(64);
  writeBuildRunV1(root,{version:1,key,package:"test",facts:[],environment:[],outputs:[{path:"run-output.txt",sha256:output,bytes:Buffer.byteLength(vector.outputs["run-output.txt"]),executable:false,template:false}],stdout,stderr,createdMs:Date.now()});
  expect(enqueueUploadV1(root,{version:1,key:"a".repeat(64),localKey:key,slot:"c".repeat(64),crate:"test",cwd:base,workspace:null,laneRoot:null,owner:"test",claimed:false,run:true,costMs:1,platform:{version:1,os:"darwin",arch:"arm64",host:"h",rustc:"d".repeat(64),toolchain:"",linker:"",cpu:""},queuedMs:Date.now()})).toBe(true);
  if(state==="down"){const directory=join(root,FLEET_POLICY_V1.layout.state);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,FLEET_POLICY_V1.layout.down),`${Date.now()}\n${Date.now()}\n`);}
  globalThis.fetch=((_url:RequestInfo|URL,init?:RequestInit)=>new Promise<Response>((_done,fail)=>init!.signal!.addEventListener("abort",()=>fail(init!.signal!.reason),{once:true}))) as typeof fetch;
  pending=drainUploadsV1(root,{SEMIO_CAS_ROOT:cas,SEMIO_REMOTE_CACHE_ENDPOINT:"http://example.invalid",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_RETRIES:"0"},{signal:stop.signal});
  const holder="unit-spool-"+createHash("sha256").update(root).digest("hex").slice(0,16),file=join(cas,"v1","p",holder+".json");let digests:string[]=[];
  for(let n=0;n<50;n++){try{digests=JSON.parse(readFileSync(file,"utf8")).digests;if(digests.length)break;}catch{}await Bun.sleep(10);}
  expect(digests.sort()).toEqual([output,stdout,stderr].sort());
 }finally{stop.abort();await pending?.catch(()=>{});globalThis.fetch=original;if(prior===undefined)delete process.env.SEMIO_CAS_ROOT;else process.env.SEMIO_CAS_ROOT=prior;rmSync(base,{recursive:true,force:true});}
});
