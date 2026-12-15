/** 🔎️ Contract: a refusal of the shared content store names the reason the store gave, bounded, so a failing upload can be diagnosed from the log line alone. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {startClusterV1} from "../🧰️cluster/🟦️.ts";
import {executeOffloadV1} from "../../🚀️offload/🔌️client/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {classifyOffloadStatusV1} from "../../🚀️offload/🩺️failure/🟦️.ts";
import {RemoteExecutionContentErrorV1,httpRemoteExecutionContentV1} from "../../🗄️content/🟦️.ts";

const HASH="a".repeat(64);
const storeOf=(status:number,body:string)=>httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:(async()=>new Response(body,{status}))as unknown as typeof fetch});
const refusal=async(run:()=>Promise<unknown>)=>{try{await run();}catch(error){return error as RemoteExecutionContentErrorV1;}throw new Error("a refusal was expected");};

test("a refused action result write names status, address and the reason of the store",async()=>{
 const error=await refusal(()=>storeOf(400,"Invalid action result: missing blob 7f").writeActionResult("",HASH,new Uint8Array([1])));
 expect(error).toBeInstanceOf(RemoteExecutionContentErrorV1);
 expect(error.code).toBe(3);
 expect(error.message).toBe(`Content store answered 400 for ac/${HASH}: Invalid action result: missing blob 7f`);
});

test("a refused blob write names the reason, long and multi-line reasons are collapsed and bounded",async()=>{
 const digest={hash:HASH,size:1};
 const error=await refusal(()=>storeOf(400,"Digest mismatch\n\n"+"x".repeat(1000)).write("",digest,new Uint8Array([1])));
 expect(error.message.startsWith(`Content store answered 400 for cas/${HASH}: Digest mismatch xxx`)).toBe(true);
 expect(error.message.length).toBeLessThanOrEqual(`Content store answered 400 for cas/${HASH}: `.length+200);
 const streamed=await refusal(()=>storeOf(507,"quota").write("",digest,(async function*(){yield new Uint8Array([1]);})()));
 expect(streamed.code).toBe(8);expect(streamed.message.endsWith(": quota")).toBe(true);
});

test("a capacity refusal preserves the store cap after its physical space figures",async()=>{
 const row=fixture.capacityRefusal,body=row.summary+" "+row.cap+" "+"x".repeat(row.paddingCharacters);
 const error=await refusal(()=>storeOf(row.http,body).write("",{hash:HASH,size:1},new Uint8Array([1])));
 expect(error.status).toBe(row.http);
 expect(error.message).toBe(`Content store answered ${row.http} for cas/${HASH}: ${body.slice(0,row.reasonCharacters)}`);
 expect(error.message).toContain(row.cap);
});

test("an accepted write and an empty refusal body keep the plain messages",async()=>{
 await storeOf(200,"").writeActionResult("",HASH,new Uint8Array([1]));
 const error=await refusal(()=>storeOf(403,"").writeActionResult("",HASH,new Uint8Array([1])));
 expect(error.message).toBe(`Content store answered 403 for ac/${HASH}`);
});

test("an oversized CAS object cannot be retried as a busy fleet worker",async()=>{
 for(const row of fixture.cases){
  const digest={hash:HASH,size:1};
  const error=await refusal(()=>storeOf(row.http,row.name).write("",digest,new Uint8Array([1])));
  expect(error.status,row.name).toBe(row.http);
  expect(error.code,row.name).toBe(row.grpc);
  expect(classifyOffloadStatusV1(error),row.name).toEqual({reason:row.reason,transient:row.transient});
 }
});

test("an output size refusal travels from the worker to the offload client once",async()=>{
 const data="refused diagnostic output",hash=createHash("sha256").update(data).digest("hex");
 const cluster=await startClusterV1();
 let uploads=0;
 const cacheFetch=(async(input,init)=>{
  if(init?.method==="PUT"&&String(input).endsWith("/cas/"+hash)){
   uploads++;
   return new Response("Entry exceeds the maximum entry size",{status:413});
  }
  return fetch(input,init);
 }) as typeof fetch;
 try{
  cluster.startWorker({cacheFetch,inlineOutputBytes:0});
  const action=await cluster.action({arguments:[process.execPath,"-e",`process.stderr.write(${JSON.stringify(data)})`]});
  const result=await executeOffloadV1({endpoint:cluster.server.grpcUrl,token:undefined,instance:"main",action,deadlineMilliseconds:15000});
  expect(result).toMatchObject({kind:"declined",reason:"infrastructure",detail:expect.stringContaining(`Content store answered 413 for cas/${hash}`)});
  expect(uploads).toBe(1);
 }finally{await cluster.stop();}
},20000);
