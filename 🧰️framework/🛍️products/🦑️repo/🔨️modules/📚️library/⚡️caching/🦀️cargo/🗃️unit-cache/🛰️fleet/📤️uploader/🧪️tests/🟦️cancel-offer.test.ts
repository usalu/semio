import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {drainUploadsV1,enqueueUploadV1} from "../🟦️.ts";
import {spoolDirectoryV1} from "../../📏️spool-size/🟦️.ts";
import vector from "./cancel-offer.json" with {type:"json"};
test("cancelled offer leaves the queued job unchanged",async()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"offer-")),root=join(base,"cache"),stop=new AbortController(),original=globalThis.fetch;
 const job={version:1 as const,key:"a".repeat(64),localKey:"b".repeat(64),slot:"c".repeat(64),crate:"test",cwd:base,workspace:null,laneRoot:null,owner:"test",claimed:vector.claimed,offer:vector.offer,costMs:1,platform:{version:1 as const,os:"darwin",arch:"arm64",host:"h",rustc:"d".repeat(64),toolchain:"",linker:"",cpu:""},queuedMs:Date.now()};
 try{expect(enqueueUploadV1(root,job)).toBe(true);const spool=spoolDirectoryV1(root),name=readdirSync(spool).find(x=>x.endsWith(".json"))!,path=join(spool,name),before=readFileSync(path,"utf8");
  globalThis.fetch=(async(_url:RequestInfo|URL,_init?:RequestInit)=>{stop.abort();return new Response(null,{status:404});}) as typeof fetch;
  await drainUploadsV1(root,{SEMIO_CAS_ROOT:join(base,"cas"),SEMIO_REMOTE_CACHE_ENDPOINT:"http://example.invalid",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_RETRIES:"0"},{idleMilliseconds:0,signal:stop.signal});
  expect(stop.signal.aborted).toBe(true);expect(readFileSync(path,"utf8")).toBe(before);
 }finally{globalThis.fetch=original;rmSync(base,{recursive:true,force:true});}
});
