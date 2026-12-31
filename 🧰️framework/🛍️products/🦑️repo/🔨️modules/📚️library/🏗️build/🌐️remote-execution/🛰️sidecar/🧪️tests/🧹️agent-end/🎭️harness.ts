/** 🎭️ One scenario of the agent's end, named by `SEMIO_AGENT_SCENARIO`: the real `runAgent` and the real supervisors of its children, with the processes, the relay, the fleet, the duties and the worker replaced by stand-ins that record what is still running. A drain `detection` fires while the detection of the tools is still awaited, before its stand-in answers: it is the last step `runAgent` awaits before it starts the worker, so this is the latest moment at which no worker may start. A drain `search` or `worker` follows 50 ms after that step began.
 * @see ./🟦️.ts */
import {expect,mock,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_DRAIN_V1} from "../../🤝️ready-drain/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

type Scenario=Readonly<{name:string;endpoint:boolean;workers:number;throwAt?:string;stopWhen?:string;drainWhen?:string;relayStopFails?:boolean}>;

const scenario=(fixture.scenarios as readonly Scenario[]).find(row=>row.name===process.env.SEMIO_AGENT_SCENARIO)!;
const root=mkdtempSync(join(tmpdir(),"agent-end-"));
const controller=new AbortController(),drain=new AbortController();
const processes:{role:string;ended:boolean}[]=[],duties:AbortSignal[]=[],open=new Set<string>(),lines:string[]=[];
const records:{executing:number;demand:unknown}={executing:0,demand:undefined};
let workers=0,drainedMs=0;
const successor={executing:3,demand:{queued:2,pinned:0,declined:0}};
drain.signal.addEventListener("abort",()=>{drainedMs=Date.now();Object.assign(records,successor);},{once:true});

const until=(signal:AbortSignal):Promise<void>=>signal.aborted?Promise.resolve():new Promise(done=>{signal.addEventListener("abort",()=>done(),{once:true});});
const reach=(step:string):void=>{
 if(scenario.drainWhen===step){if(step==="detection")drain.abort();else setTimeout(()=>drain.abort(),50);}
 if(scenario.stopWhen===step)setTimeout(()=>controller.abort(),50);
 if(scenario.throwAt===step)throw Error(`${step} broke`);
};
const held=(name:string)=>async(options:Readonly<{signal:AbortSignal}>):Promise<void>=>{open.add(name);await until(options.signal);open.delete(name);};
const duty=async(context:Readonly<{signal:AbortSignal}>):Promise<void>=>{duties.push(context.signal);};
const replace=async(path:string,standIns:Readonly<Record<string,unknown>>):Promise<void>=>{const original={...await import(path)};mock.module(path,()=>({...original,...standIns}));};

await replace("../../../../../../🤝️shared-worktree/🌿️git/🧯️fsmonitor/🟦️.ts",{keepFsmonitorBoundV1:duty});
await replace("../../🛡️guard/🟦️.ts",{changeGuardV1:duty});
await replace("../../☕️awake/🟦️.ts",{keepAwakeV1:duty});
await replace("../../⏸️release-yield/🟦️.ts",{writeWorkerExecutingV1:(_root:string,running:number)=>{records.executing=running;},writeRemoteDemandV1:(_root:string,demand:unknown)=>{records.demand=demand;}});
await replace("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts",{syncFleetIdentityV1:async()=>({}),readFleetMachineV1:()=>({originId:"g1-test",group:"g1",storeRoot:root})});
await replace("../../../../🌐️remote-cache/🔌️keep-alive/🚇️relay/🟦️.ts",{markCacheRelayHostV1:()=>{},startCacheRelayV1:async()=>{open.add("relay");return {path:"relay",stop:async()=>{open.delete("relay");if(scenario.relayStopFails===true)throw Error("relay broke");}};}});
await replace("../../../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts",{watchFleetAddressSetV1:held("address-watch"),advertiseFleetServiceV1:held("advertisement"),readFleetAddressSetV1:async()=>undefined});
await replace("../../../../🌐️remote-cache/🛰️fleet/📣️publication/🟦️.ts",{fleetGroupViewV1:async()=>undefined});
await replace("../../../../🌐️remote-cache/🛰️fleet/🟦️.ts",{readLocalFleetCacheFactsV1:()=>undefined,refreshFleetCacheFactsV1:async()=>{reach("search");},remoteCacheFetchV1:()=>async()=>new Response(null,{status:503})});
await replace("../../../🧭️endpoint/🟦️.ts",{resolveRemoteExecutionEndpointV1:()=>scenario.endpoint?{endpoint:"http://127.0.0.1:1"}:undefined});
await replace("../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts",{fleetFetchContextV1:()=>({})});
await replace("../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🪞️mirror/🟦️.ts",{refreshFleetMirrorStateV1:async()=>{}});
await replace("../../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts",{cacheAreaHomeV1:()=>({directory:root})});
await replace("../../../👷️worker/🏠️home/🟦️.ts",{remoteExecutionHomeBlobLimitV1:(maximum:number)=>maximum});
await replace("../../../🚀️offload/🧰️toolchain/🟦️.ts",{detectWorkerRustcV1:()=>({toolchain:{targets:[]},properties:[],tools:{}})});
await replace("../../../🚀️offload/🧰️command/🛠️worker-tools/🟦️.ts",{detectWorkerCommandsV1:async()=>{reach("detection");return {properties:[],tools:{}};}});
await replace("../../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts",{detectWorkerCheckoutTestsV1:async()=>undefined});
await replace("../../../🌡️load/🟦️.ts",{remoteExecutionCoordinatorV1:()=>false,remoteExecutionOriginV1:()=>"g1-test"});
await replace("../../../🛰️agent/🩺️readiness/🟦️.ts",{checkRemoteExecutionAgentReadinessV1:()=>undefined});
await replace("../../../🛰️agent/🟦️.ts",{runRemoteExecutionAgentV1:async(options:Readonly<{signal:AbortSignal;onRunning(running:number):void;onDemand(demand:unknown):void}>)=>{workers++;options.onRunning(1);options.onDemand({queued:1,pinned:0,declined:0});reach("worker");await until(scenario.stopWhen===undefined?AbortSignal.any([options.signal,drain.signal]):options.signal);if(drain.signal.aborted){options.onRunning(0);options.onDemand(undefined);}}});

const {runAgent}=await import("../../👷️agent/🟦️.ts");

test(scenario.name,async()=>{
 const spawn=Bun.spawn,every=globalThis.setInterval,forget=globalThis.clearInterval,intervals=new Set<unknown>();
 (Bun as {spawn:unknown}).spawn=(command:readonly string[],options:Readonly<{ipc?(message:unknown):void}>)=>{
  const row={role:command[2]!,ended:false};
  let end=():void=>{};
  const exited=new Promise<number>(done=>{end=()=>{row.ended=true;done(0);};});
  processes.push(row);
  return {pid:0,exited,kill:()=>end(),send:()=>options.ipc?.({type:READY_DRAIN_V1.acknowledgment}),stderr:new ReadableStream({start:stream=>stream.close()})};
 };
 globalThis.setInterval=((...input:Parameters<typeof setInterval>)=>{const timer=every(...input);intervals.add(timer);return timer;}) as typeof setInterval;
 globalThis.clearInterval=((timer:Parameters<typeof clearInterval>[0])=>{intervals.delete(timer);forget(timer);}) as typeof clearInterval;
 try{
  if(scenario.drainWhen==="start")drain.abort();
  const running=runAgent({root,environment:{SEMIO_LANGUAGE:"en"},signal:controller.signal,drain:drain.signal,write:line=>{lines.push(line);}});
  if(scenario.throwAt===undefined)await running;else await expect(running).rejects.toThrow(`${scenario.throwAt} broke`);
  expect(workers).toBe(scenario.workers);
  if(scenario.drainWhen==="search")expect(Date.now()-drainedMs).toBeLessThan(10_000);
  expect([...new Set(processes.map(row=>row.role))]).toEqual(expect.arrayContaining(["graph","pool","spool"]));
  expect(processes.filter(row=>!row.ended)).toEqual([]);
  expect([...open]).toEqual([]);
  expect(intervals.size).toBe(0);
  expect(records).toEqual(scenario.drainWhen===undefined?{executing:0,demand:undefined}:successor);
  expect(duties.map(signal=>signal.aborted)).toEqual([true,true,true]);
  expect(lines.filter(line=>line.includes("did not end cleanly")&&line.includes(" / Agent: ")).length).toBe(scenario.relayStopFails===true?1:0);
 }finally{
  (Bun as {spawn:unknown}).spawn=spawn;
  globalThis.setInterval=every;globalThis.clearInterval=forget;
  controller.abort();
  rmSync(root,{recursive:true,force:true});
 }
},120_000);

