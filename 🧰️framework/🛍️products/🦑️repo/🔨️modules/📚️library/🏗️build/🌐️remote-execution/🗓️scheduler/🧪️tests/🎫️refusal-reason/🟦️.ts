/** 🎫️ Contract: a free job (`repo fleet run --on any`) whose workers all refuse for momentary reasons waits in the queue of a real scheduler and runs on the first worker that gets free, however long the workers' own reasons are: the reason travels as a typed field over the real gRPC wire and no text decides.
 * @see ./🔣️.json, ../../🟦️.ts */
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import {startGrpcServerV1} from "../../../📡️wire/🚪️grpc/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {remoteExecutionHandlersV1} from "../../../🖥️server/🟦️.ts";
import {runFleetRunCliV1} from "../../../🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts";
import {checkoutExecutionHostV1,checkoutTestPlatformV1} from "../../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {REMOTE_OPERATION_PROPERTY_V1} from "../../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import type {RemoteExecutionDigestV1,RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();results=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:sha(bytes),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){this.blobs.set(digest.hash,source instanceof Uint8Array?source:new Uint8Array());}
 async readActionResult(_:string,hash:string){return this.results.get(hash);}
 async writeActionResult(_:string,hash:string,result:Uint8Array){this.results.set(hash,result);}
}

const long=(text:string,characters:number)=>(text+"; ").repeat(Math.ceil(characters/(text.length+2))).slice(0,characters);
const host=process.platform+"-"+process.arch,origins=Array.from({length:fixture.workers},(_,at)=>"g1-w"+String(at).padStart(2,"0"));

async function run(freed:string|null,seconds:number){
 const memory=new Memory(),root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"refusal-reason-")),progress:string[]=[],written:string[]=[],refused:string[]=[];
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:30,lingerSeconds:1,leaseSeconds:300,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:1,loadExpireSeconds:120,refusalCooldownSeconds:1,replicaWaitSeconds:0.2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:100});
 const server=await startGrpcServerV1({host:"127.0.0.1",port:0,handlers:remoteExecutionHandlersV1(memory,scheduler,{maximumBatchBytes:1048576})}),stop=new AbortController();
 let free=false;
 const busy=new Set<string>(),loops=origins.map(async(origin,at)=>{
  const properties=[...checkoutTestPlatformV1(checkoutExecutionHostV1(host as never),undefined,origin).filter(row=>row.name!=="semio-offload"),{name:REMOTE_OPERATION_PROPERTY_V1,value:"leases"}];
  const id=scheduler.register({version:1,name:origin,origin,properties,concurrency:2,sandbox:"isolated-root",confinement:"none",network:"unenforced"} as never).id;
  scheduler.acceptLoad({version:1,origin,platform:{key:host,os:process.platform==="darwin"?"macos":process.platform,arch:process.arch,toolchain:"a".repeat(16),target:"t"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:8000,load:1,headroom:true,wallMs:Date.now(),worker:{state:"idle",concurrency:2,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}},need:{admits:true,availableMegabytes:12000,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]}} as never);
  while(!stop.signal.aborted){
   if(busy.has(origin)&&!(origin===freed&&free)){await Bun.sleep(50);continue;}
   const {task}=await scheduler.poll(id,100,stop.signal);
   if(!task)continue;
   if(origin===freed&&free){
    const result={version:1,kind:"operation",origin,operation:"leases status",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""}};
    scheduler.report(id,task.id,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0,stdout_raw:new TextEncoder().encode(JSON.stringify(result))})).toString("base64")});
    continue;
   }
   const reason=fixture.reasons[at%fixture.reasons.length]!;refused.push(origin);busy.add(origin);
   scheduler.report(id,task.id,{version:1,outcome:"refused",refusal:reason.refusal as never,status:{code:8,message:`${long(reason.en,reason.characters/2)} / ${long(reason.de,reason.characters/2)}`},actionResult:null});
  }
 });
 try{
  const ship=async(input:Readonly<{platform:readonly RemoteExecutionPropertyV1[]}>)=>{
   const command=memory.put(encodeProtobufV1(REAPI_V1.command,{arguments:["t"],platform:{properties:[...input.platform]}}));
   const action=memory.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:sha(new Uint8Array()),size_bytes:0},do_not_cache:true,platform:{properties:[...input.platform]}}));
   return{digest:{hash:action.hash,size_bytes:action.size},repair:async()=>undefined,release:async()=>{}};
  };
  const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>{progress.push(line);if(line.includes("waiting in the scheduler queue"))setTimeout(()=>{free=true;},300);},ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>origins.map(origin=>({origin})),openSession:async()=>({endpoint:server.url,content:memory,instance:"main",executionToken:undefined,workspace:undefined}),ship}};
  const began=Date.now(),code=await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+seconds],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},(line:string)=>{written.push(line);},ports as never);
  return{code,result:JSON.parse(written.at(-1)!),refused:refused.length,progress,milliseconds:Date.now()-began};
 }finally{stop.abort();await Promise.all(loops);await server.stop();scheduler.close();rmSync(root,{recursive:true,force:true});}
}

test("twenty busy workers with long bilingual reasons: the free job waits and runs on the one that gets free",async()=>{
 const got=await run(fixture.free,fixture.waitSeconds);
 expect({code:got.code,result:got.result,progress:got.progress}).toMatchObject({code:0,result:{kind:"done",worker:fixture.free}});
 expect(got.refused).toBeGreaterThanOrEqual(4);
 expect(got.progress.filter(line=>line.includes("waiting in the scheduler queue"))).toHaveLength(1);
},60_000);

test("when nobody gets free the job ends with its budget and names the last reason per worker",async()=>{
 const got=await run(null,fixture.nobodySeconds);
 expect(got.code).toBe(2);
 expect(got.milliseconds).toBeGreaterThanOrEqual(fixture.nobodySeconds*1000-50);
 expect(got.milliseconds).toBeLessThan(fixture.nobodySeconds*1000+8000);
 expect(got.result.fault.code).toBe("unavailable");
 for(const [language,text] of [["en","last reason per worker: "],["de","letzter Grund je Worker: "]] as const){
  expect(got.result.fault[language]).toContain(text);
  for(const origin of origins)expect(got.result.fault[language]).toMatch(new RegExp(origin+" (replica|implementation)-behind","u"));
 }
},60_000);
