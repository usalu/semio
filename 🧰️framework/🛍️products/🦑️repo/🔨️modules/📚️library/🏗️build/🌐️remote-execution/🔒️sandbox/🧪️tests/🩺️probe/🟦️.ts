/** 🩺️ Law: on a host with a sandbox of its own a worker in `auto` runs with that sandbox or takes no work: it says why (refused and slow told apart), asks again after growing pauses without a restart, and a sandbox that does not start for a unit refuses that unit; the private root stays for who names it and for hosts without a sandbox.
 * Probe, pause, host and scheduler are injected; nothing is waited for but the one time limit of a real probe process.
 * @see ../../🟦️.ts, ../../../👷️worker/🟦️.ts, ../../../🛰️agent/🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testScratchRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {requireRemoteExecutionShapeV1,type RemoteExecutionDigestV1} from "../../../🟦️.ts";
import * as why from "../../../🌡️load/🔎️why/🟦️.ts";
import type {RemoteExecutionLoadReportV1,RemoteExecutionWorkerStateV1} from "../../../🌡️load/🟦️.ts";
import {executeRemoteExecutionActionV1,runRemoteExecutionWorkerV1} from "../../../👷️worker/🟦️.ts";
import {runRemoteExecutionAgentV1} from "../../../🛰️agent/🟦️.ts";
import * as sandbox from "../../🟦️.ts";
import cases from "./🔣️.json";

type Kind="confines"|"refused"|"slow";
type Case={id:string;requested:"auto"|"isolated-root";platform:string;answers:Kind[];sandbox:string|null;pauses:number[];reasons:string[]};
const table=cases.cases as unknown as Case[];
const folder=mkdtempSync(join(testScratchRootV1("rexec-sandbox-probe"),"scratch-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const blobs=new Map<string,Uint8Array>();
const put=(bytes:Uint8Array):RemoteExecutionDigestV1=>{const digest={hash:sha(bytes),size:bytes.length};blobs.set(digest.hash,bytes);return digest;};
const content={has:async(_:string,hash:string)=>blobs.has(hash),missing:async(_:string,digests:readonly RemoteExecutionDigestV1[])=>digests.filter(digest=>!blobs.has(digest.hash)),read:async(_:string,digest:RemoteExecutionDigestV1)=>blobs.get(digest.hash),stream:async(_:string,digest:RemoteExecutionDigestV1)=>{const bytes=blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;},write:async(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array)=>{blobs.set(digest.hash,source);},readActionResult:async()=>undefined,writeActionResult:async()=>{}} as unknown as RemoteExecutionContentV1;
const action=(script:string):RemoteExecutionDigestV1=>{
 const root=put(encodeProtobufV1(REAPI_V1.directory,{files:[],directories:[],symlinks:[]})),command=put(encodeProtobufV1(REAPI_V1.command,{arguments:[process.execPath,"-e",script],environment_variables:[],output_files:[],output_directories:[],output_paths:[],working_directory:""}));
 return put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},input_root_digest:{hash:root.hash,size_bytes:root.size}}));
};
const LOST="process.stderr.write('sandbox-exec: sandbox_apply: Operation not permitted\\n');process.exit(71)";
/** 🎭️ A strategy under the name of a host's sandbox that starts the action as it is, so every host can play a mac. */
const stub=(name:"darwin-sandbox"|"linux-sandbox")=>({name,available:()=>true,wrap:(spec:{argv:readonly string[];env:Readonly<Record<string,string>>;cwd:string})=>({argv:spec.argv,env:spec.env,cwd:spec.cwd})});
/** 🔁️ A probe that gives the answers in order and stops the worker once there is none left. */
const probes=(answers:readonly Kind[],stop:AbortController,steps:string[]=[])=>{const left=[...answers];return async()=>{const kind=left.shift();if(kind===undefined){stop.abort();return {kind:"refused" as const,detail:"stopped"};}steps.push(`probe ${kind}`);return kind==="confines"?{kind}:{kind,detail:"exit 71"};};};
const registration={version:1,id:"worker",heartbeatSeconds:60,pollSeconds:1,leaseSeconds:60,cache:{url:"http://store.invalid",relative:false},language:"none"};

test("auto never falls back to the private root on a host with a sandbox of its own",()=>{
 const foreign=process.platform==="linux"?"darwin":"linux";
 expect(()=>sandbox.selectRemoteExecutionSandboxV1("auto",foreign),"its sandbox does not answer here").toThrow(/sandbox-strategy-not-available-on-this-host/u);
});

test("the private root stays for who names it and for a host without a sandbox",()=>{
 expect(sandbox.selectRemoteExecutionSandboxV1("isolated-root","darwin").name).toBe("isolated-root");
 expect(sandbox.selectRemoteExecutionSandboxV1("auto","win32").name).toBe("isolated-root");
});

test("the case table and the independent model agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 expect(JSON.parse(run.stdout)).toEqual(Object.fromEntries(table.map(row=>[row.id,{sandbox:row.sandbox,pauses:row.pauses,reasons:row.reasons}])));
});

for(const row of table)test(`waiting: ${row.id}`,async()=>{
 const stop=new AbortController(),pauses:number[]=[],reasons:string[]=[],left=[...row.answers];
 const prove=async()=>{const kind=left.shift()!;return kind==="confines"?{kind}:{kind,detail:"exit 71"};};
 const found=await sandbox.awaitRemoteExecutionSandboxV1({requested:row.requested,signal:stop.signal,seams:{platform:row.platform,prove,pause:async milliseconds=>{pauses.push(milliseconds);if(left.length===0)stop.abort();}},refused:kind=>{reasons.push(kind);}});
 expect({sandbox:found?.name??null,pauses,reasons}).toEqual({sandbox:row.sandbox,pauses:row.pauses,reasons:row.reasons});
});

test("a real probe process is confined, refused with its exit and first line, or slow",async()=>{
 const prove=(script:string,milliseconds:number=60_000)=>sandbox.proveRemoteExecutionSandboxV1([process.execPath,"-e",script],milliseconds);
 expect(await prove("process.exit(0)")).toEqual({kind:"confines"});
 expect(await prove(LOST)).toEqual({kind:"refused",detail:"exit 71 sandbox-exec: sandbox_apply: Operation not permitted"});
 expect(await sandbox.proveRemoteExecutionSandboxV1([join(folder,"no-launcher")],60_000)).toMatchObject({kind:"refused"});
 expect(await prove("setInterval(()=>{},1000)",200)).toEqual({kind:"slow",detail:"0.2 s"});
},30_000);

test("the reasons say refused, slow and lost apart, in both languages, in the closed shape",()=>{
 const rows=(["refused","slow","lost"] as const).map(kind=>why.remoteExecutionSandboxWhyV1(kind,"x".repeat(400),180));
 for(const row of rows){requireRemoteExecutionShapeV1("WorkerWhy",row,"closed");expect(row.code).toBe("sandbox-unavailable");expect(row.en+row.de).not.toMatch(/\{[a-z]+\}/u);}
 expect(new Set(rows.flatMap(row=>[row.en,row.de])).size).toBe(6);
});

test("the launcher that could not start or set up is told apart from an action that failed",()=>{
 const lost=(name:"darwin-sandbox"|"linux-sandbox"|"isolated-root",code:number,text:string)=>sandbox.remoteExecutionSandboxLostV1(name,"/usr/bin/sandbox-exec",code,new TextEncoder().encode(text));
 expect(lost("darwin-sandbox",71,"sandbox-exec: sandbox_apply: Operation not permitted\n")).toBe("sandbox-exec: sandbox_apply: Operation not permitted");
 expect(lost("darwin-sandbox",127,"Cannot start /usr/bin/sandbox-exec: ENOENT\n")).toBeDefined();
 expect(lost("linux-sandbox",1,"bwrap: Creating new namespace failed\n")).toBeDefined();
 expect([lost("darwin-sandbox",1,"error[E0425]: cannot find value\n"),lost("darwin-sandbox",0,"sandbox-exec: note\n"),lost("isolated-root",71,"sandbox-exec: x\n")]).toEqual([undefined,undefined,undefined]);
});

test("a unit whose sandbox does not start is refused and has no result; an ordinary failure stays a result",async()=>{
 const run=(script:string)=>executeRemoteExecutionActionV1({instance:"main",action:action(script),timeoutSeconds:60,content,directory:folder,workerName:"w",sandbox:stub("darwin-sandbox"),materialize:"copy",inlineOutputBytes:1024,signal:new AbortController().signal,actions:"any"} as never);
 const lost=await run(LOST);
 expect([lost.outcome,lost.refusal,lost.actionResult]).toEqual(["refused","not-ready",null]);
 expect(lost.status.message).toContain("was not run");expect(lost.status.message).toContain("nicht ausgeführt");
 expect((await run("process.stderr.write('error: no\\n');process.exit(1)")).outcome).toBe("completed");
});

test("a worker registers only after its probe confines, and says why until then",async()=>{
 const stop=new AbortController(),steps:string[]=[],states:RemoteExecutionWorkerStateV1[]=[],answers=probes(["refused","slow","confines"],stop,steps);
 const transport=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
  const path=new URL(String(input)).pathname;
  if(path==="/v1/workers"){const body=JSON.parse(String(init?.body)) as {sandbox:string;confinement:string};steps.push(`register ${body.sandbox} ${body.confinement}`);stop.abort();return Response.json(registration);}
  return Response.json({version:1,known:true,cancel:[],task:null});
 },{preconnect:fetch.preconnect});
 await runRemoteExecutionWorkerV1({scheduler:"http://scheduler.invalid",fetch:transport,content,concurrency:1,directory:join(folder,"start"),sandbox:"auto",materialize:"copy",maximumBlobBytes:4096,inlineOutputBytes:4096,actions:"rustc",signal:stop.signal,observe:state=>{states.push(state);},sandboxSeams:{platform:"darwin",prove:answers,pause:async()=>{},strategy:()=>stub("darwin-sandbox")}});
 expect(states.slice(0,2).map(state=>[state.state,state.why?.code]),"why it takes no work").toEqual([["absent","sandbox-unavailable"],["absent","sandbox-unavailable"]]);
 expect(steps).toEqual(["probe refused","probe slow","probe confines","register darwin-sandbox full"]);
},30_000);

test("a worker that loses its sandbox refuses the unit, asks for no other until a probe confines, and then goes on",async()=>{
 const stop=new AbortController(),steps:string[]=[],states:RemoteExecutionWorkerStateV1[]=[],digest=action(LOST);let polls=0;
 const transport=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{
  const path=new URL(String(input)).pathname;
  if(path==="/v1/workers")return Response.json(registration);
  if(path.endsWith("/poll")){steps.push("poll");if(polls++>0){stop.abort();return Response.json({version:1,known:true,cancel:[],task:null});}return Response.json({version:1,known:true,cancel:[],task:{id:"t.1",instance:"main",action:digest,timeoutSeconds:10,attempt:1}});}
  if(path.endsWith("/result")){const body=JSON.parse(String(init?.body)) as {outcome:string;refusal?:string};steps.push(`report ${body.outcome} ${body.refusal}`);return Response.json({accepted:true});}
  return Response.json({version:1,known:true,cancel:[]});
 },{preconnect:fetch.preconnect});
 let free:()=>void=()=>{};const reported=new Promise<void>(done=>{free=done;});
 const answers=probes(["confines","refused","confines"],stop,steps);let asked=0;
 await runRemoteExecutionWorkerV1({scheduler:"http://scheduler.invalid",fetch:transport,content,concurrency:1,directory:join(folder,"lost"),sandbox:"auto",materialize:"copy",maximumBlobBytes:4096,inlineOutputBytes:4096,actions:"any",signal:stop.signal,observe:state=>{states.push(state);},admit:async()=>({admit:true}),onEvent:event=>{if(event.detail.startsWith("t.1 refused"))free();},sandboxSeams:{platform:"darwin",prove:async()=>{if(asked++>0)await reported;return answers();},pause:async()=>{},strategy:()=>stub("darwin-sandbox")}});
 expect(steps).toEqual(["probe confines","poll","report refused not-ready","probe refused","probe confines","poll"]);
 expect(states.some(state=>state.state==="refusing"&&state.why?.code==="sandbox-unavailable")).toBe(true);
},30_000);

test("the load report of an agent whose sandbox does not answer carries the reason and no headroom",async()=>{
 const stop=new AbortController(),reports:RemoteExecutionLoadReportV1[]=[];
 const view={host:{version:1,atMs:Date.now()+86_400_000,platform:"darwin",cores:8,totalMegabytes:65536,availableMegabytes:60000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null},grants:[],waiters:[]} as never;
 const transport=Object.assign(async(input:RequestInfo|URL,init?:RequestInit)=>{if(new URL(String(input)).pathname==="/v1/fleet/load")reports.push(JSON.parse(String(init?.body)) as RemoteExecutionLoadReportV1);return Response.json({});},{preconnect:fetch.preconnect});
 const agent=runRemoteExecutionAgentV1({root:folder,environment:{SEMIO_UNIT_CACHE_TOOLCHAIN:"rustc 1.0.0-nightly (abcdef 2026-07-20)\nhost: aarch64-apple-darwin\n",SEMIO_FLEET_ORIGIN:"g1-test"},origin:"g1-test",scheduler:"http://scheduler.invalid",fetch:transport,concurrency:1,directory:join(folder,"agent"),sandbox:"auto",materialize:"copy",maximumBlobBytes:1048576,inlineOutputBytes:0,loadIntervalSeconds:1,signal:stop.signal,view:async()=>view,sandboxSeams:{platform:"darwin",prove:async()=>({kind:"refused",detail:"exit 71"}),pause:(_,signal)=>new Promise<void>(done=>{signal.addEventListener("abort",()=>{done();},{once:true});})}});
 try{
  for(const end=Date.now()+15_000;!reports.some(row=>row.worker.why?.code==="sandbox-unavailable");await Bun.sleep(20))if(Date.now()>end)throw Error("no report with the reason");
  const row=reports.find(item=>item.worker.why?.code==="sandbox-unavailable")!;
  requireRemoteExecutionShapeV1("LoadReport",row,"closed");
  expect([row.worker.state,row.headroom]).toEqual(["absent",false]);
 }finally{stop.abort();await agent.catch(()=>undefined);}
},30_000);
