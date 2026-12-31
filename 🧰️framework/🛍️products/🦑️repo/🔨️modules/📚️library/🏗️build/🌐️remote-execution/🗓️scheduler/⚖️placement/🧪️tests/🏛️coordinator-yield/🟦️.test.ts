import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {expect,test} from "bun:test";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema.json" with {type:"json"};
import loadSchema from "../../../../🌡️load/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testScratchRootV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {placementAnyCandidateV1,placementIdleCountV1,placementReservedV1,planDispatchV1,type PlacementOperationV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../🟦️.ts";
import {placementStandingV1} from "../../🗣️standing/🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSnapshotV1} from "../../../🟦️.ts";
import type {RemoteExecutionLoadReportV1} from "../../../../🌡️load/🟦️.ts";
import {runRemoteExecutionAgentV1} from "../../../../🛰️agent/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../../📡️wire/📦️protobuf/🟦️.ts";
import {requireRemoteExecutionShapeV1,type RemoteExecutionDigestV1} from "../../../../🟦️.ts";

type Case=(typeof fixture.cases)[number];
const now=1_000_000;
const properties=(names:readonly string[])=>names.map(name=>({name,value:"1"}));
const operation=(item:Case):PlacementOperationV1=>({id:"op",platform:properties(item.operation.requires),tried:new Set(),requester:item.operation.requester??undefined,...item.operation.submittedBy===null?{}:{submittedBy:item.operation.submittedBy},peakMegabytes:item.operation.peakMegabytes});
const workers=(item:Case):PlacementWorkerV1[]=>item.workers.map(row=>({id:row.origin,name:row.origin,origin:row.origin,properties:[...properties(row.properties),{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"}],concurrency:4,running:0,waiting:true,draining:row.draining,refusedUntilMs:0}));
const report=(origin:string,cores:number,load:number|null,freeMegabytes:number,memoryMegabytes:number,headroom:boolean):RemoteExecutionLoadReportV1=>({version:1,origin,platform:{key:"k",os:"macos",arch:"arm64",toolchain:null,target:null},capacity:{cores,memoryMegabytes},running:0,queued:0,pressure:"normal",freeMegabytes,load,headroom,wallMs:now,worker:{state:"idle",concurrency:4,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}});
const table=(item:Case)=>new Map<string,RemoteExecutionLoadEntryV1>(item.workers.map(row=>[row.origin,{receivedAtMs:now,offloadedIn:0,offloadedOut:0,refused:0,report:report(row.origin,row.cores,row.load,row.freeMegabytes,row.memoryMegabytes,row.headroom)}]));

test("the fixture is of its schema and states the live policy",()=>{
 expect(validateJsonSchemaSubset(schema,fixture,schema)).toEqual([]);
 const {coordinatorOriginSuffix}=loadSchema.definitions.Policy.const;
 expect(fixture.policy).toEqual({coordinatorOriginSuffix});
});

test("a coordinator is never given another machine's action, whatever its load, its memory and whether others can take it",()=>{
 for(const item of fixture.cases){
  const all=workers(item),loads=table(item),wanted=operation(item);
  const reserved=all.some(worker=>placementReservedV1(wanted,worker));
  const assigned=planDispatchV1([wanted],all,loads,now)[0]?.worker??null;
  const placed:{name:string;reserved:boolean;assigned:string|null}={name:item.name,reserved,assigned},wantedPlacement:typeof placed={name:item.name,...item.expected};
  expect(placed).toEqual(wantedPlacement);
  expect(placementIdleCountV1(wanted,all,loads,now).candidates>0,item.name).toBe(assigned!==null);
  if(assigned===null&&all.every(worker=>worker.origin.endsWith("-server")))expect(placementAnyCandidateV1(wanted,all,loads),item.name).toBe(false);
 }
});

test("a reserved coordinator says why in English and German and is not counted as compatible",()=>{
 const item=fixture.cases.find(row=>row.expected.reserved)!,standing=placementStandingV1(operation(item),workers(item),table(item),now),row=standing.rows.find(each=>each.key==="g1-server")!;
 expect(row.state).toBe("reserved");
 expect(row.why).toContain("executes nothing for other machines");
 expect(row.why).toContain("führt nichts für andere Rechner aus");
 expect(standing.compatible).toBe(1);
 expect(standing.fit).toBe(1);
});

class Memory{
 blobs=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:createHash("sha256").update(bytes).digest("hex"),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async readActionResult(){return undefined;}
 action(extra:readonly {name:string;value:string}[],salt:string):RemoteExecutionDigestV1{
  const command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties:[...extra]}}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(salt)}));
 }
}

test("the scheduler answers another machine at once when only the idle coordinator could take its action, exactly as without a compatible worker",async()=>{
 const memory=new Memory();
 const scheduler=new RemoteExecutionSchedulerV1({content:memory as never,unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now});
 scheduler.acceptLoad(report("g1-m05",8,1,8000,16384,true));scheduler.acceptLoad(report("g1-server",8,1,12000,32768,true));
 scheduler.register({version:1,name:"hub",host:"h",platform:"darwin-arm64",properties:[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"}],concurrency:4,sandbox:"isolated-root",runtime:"t",origin:"g1-server",capacity:{cores:8,memoryMegabytes:32768},confinement:"none",network:"unenforced"});
 const answered=async(mode:string,salt:string)=>{
  const rows:RemoteExecutionSnapshotV1[]=[],abort=new AbortController(),done=(async()=>{for await(const row of scheduler.execute({instance:"main",action:memory.action([{name:"OSFamily",value:"macos"},{name:"semio-origin",value:"g1-m05"},{name:"semio-offload",value:mode}],salt),skipCacheLookup:false},abort.signal))rows.push(row);})();
  await Bun.sleep(50);const status=rows.at(-1)?.outcome?.status;abort.abort();await done.catch(()=>undefined);return status;
 };
 const declined=await answered("if-idle","declined"),failed=await answered("queue","failed");
 expect(declined?.code).toBe(8);expect(declined?.message).toContain("1 workers, 0 compatible");
 expect(failed?.message).toContain("No other machine can take the action");
 expect(scheduler.idleFor("g1-m05").candidates).toBe(0);
});

test("the build agent of a coordinator registers no worker and still reports its load, with the reason in English and German",async()=>{
 const root=mkdtempSync(join(testScratchRootV1("rexec-hub"),"scratch-")),reports:RemoteExecutionLoadReportV1[]=[],others:string[]=[],controller=new AbortController();
 const server=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){
  const path=new URL(request.url).pathname;
  if(path==="/v1/fleet/load")reports.push(await request.json() as RemoteExecutionLoadReportV1);else others.push(path);
  return new Response("{}",{status:200});
 }});
 const view={host:{version:1,atMs:Date.now()+86_400_000,platform:"darwin",cores:8,totalMegabytes:65536,availableMegabytes:60000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null},grants:[],waiters:[]} as never;
 const agent=runRemoteExecutionAgentV1({root,environment:{SEMIO_UNIT_CACHE_TOOLCHAIN:"rustc 1.0.0-nightly (abcdef 2026-07-20)\nhost: aarch64-apple-darwin\n",SEMIO_FLEET_ORIGIN:"g1-server"},origin:"g1-server",scheduler:`http://127.0.0.1:${server.port}`,concurrency:4,directory:join(root,"work"),sandbox:"isolated-root",materialize:"copy",maximumBlobBytes:1048576,inlineOutputBytes:0,loadIntervalSeconds:1,signal:controller.signal,view:async()=>view});
 try{
  for(const end=Date.now()+15_000;reports.length<2;await Bun.sleep(50))if(Date.now()>end)throw Error("no load report");
  for(const row of reports){
   requireRemoteExecutionShapeV1("LoadReport",row,"closed");
   expect(row).toMatchObject({origin:"g1-server",worker:{state:"absent",why:{code:"policy-off"}}});
   expect(row.worker.why!.en).toContain("coordinator");expect(row.worker.why!.de).toContain("Koordinator");
  }
  expect(others).toEqual([]);
 }finally{controller.abort();await agent.catch(()=>undefined);server.stop(true);rmSync(root,{recursive:true,force:true});}
});

test("the Python oracle agrees with every case",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toContain('"failures": []');
 expect(run.status).toBe(0);
});
