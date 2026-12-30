/** 🚧️ Contract: a worker whose machine holds itself back from its cache takes no jobs and says since when and until when; once the hold ended it takes them again without having used up the probe, and the pause of its content client ends within seconds as well. */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {testScratchRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {cacheRefusalPathV1,createCacheRefusalHoldsV1} from "../../../../🌐️remote-cache/🛰️fleet/🚧️refusal/🟦️.ts";
import {httpRemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {requireRemoteExecutionShapeV1} from "../../../🟦️.ts";
import {eventuallyV1,startClusterV1,type ClusterV1} from "../../../🧪️tests/🧰️cluster/🟦️.ts";
import {runRemoteExecutionAgentV1} from "../../🟦️.ts";
import {remoteExecutionCacheHoldRefusalV1,remoteExecutionCacheHoldWhyV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];let cluster:ClusterV1|undefined;
afterEach(async()=>{await cluster?.stop().catch(()=>{});cluster=undefined;for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=(label:string):string=>{const path=mkdtempSync(join(testScratchRootV1("rexec-cache-hold"),label+"-"));scratch.push(path);return path;};

test("the sentence of a held-back worker is the one of the independent Python rendering",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 for(const hold of vectors.holds){
  expect(remoteExecutionCacheHoldWhyV1(hold)).toEqual({code:"no-headroom",en:hold.en,de:hold.de});
  expect(remoteExecutionCacheHoldRefusalV1(hold)).toEqual({admit:false,reason:"not-ready",why:`${hold.en} / ${hold.de}`});
 }
});

test("a held-back worker takes no job, and takes it once the hold ended without having used up the probe",async()=>{
 cluster=await startClusterV1({workers:0,root:temporary("cluster"),scheduler:{refusalCooldownSeconds:1}});
 const root=temporary("agent"),controller=new AbortController(),expected=vectors.holds[0]!,events:string[]=[];let at=expected.sinceMs,key="";
 const holds=createCacheRefusalHoldsV1({root,policy:{holdBaseMilliseconds:expected.untilMs-expected.sinceMs,holdMaximumMilliseconds:600000,holdFactor:2,observeMilliseconds:0},now:()=>at});
 const host={version:1,atMs:Date.now()+86_400_000,platform:"darwin",cores:8,totalMegabytes:65536,availableMegabytes:60000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null};
 const agent=runRemoteExecutionAgentV1({root,environment:{SEMIO_UNIT_CACHE_TOOLCHAIN:"rustc 1.0.0-nightly (abcdef 2026-07-20)\nhost: aarch64-apple-darwin\n",SEMIO_FLEET_ORIGIN:"g1-held"},origin:"g1-held",scheduler:cluster.server.workerUrl,concurrency:4,directory:join(root,"work"),sandbox:"isolated-root",materialize:"copy",maximumBlobBytes:1048576,inlineOutputBytes:0,loadIntervalSeconds:1,signal:controller.signal,view:async()=>({host,grants:[],waiters:[]}) as never,admitRetryMilliseconds:200,actions:"any",unconfinedForTests:true,network:"deny",confinement:"best-effort",held:endpoint=>{key=`unreachable:${new URL(endpoint).origin}`;return holds.peek(key);},onEvent:event=>{events.push(event.stage);}});
 const load=async():Promise<any>=>(await fetch(cluster!.server.workerUrl+"/v1/fleet/load")).json(),row=async():Promise<any>=>(await load()).machines.find((machine:any)=>machine.origin==="g1-held");
 await eventuallyV1(async()=>(await row())?.worker?.state==="idle"&&key!=="",30000,"the worker joined and asks about the hold of its cache");
 holds.refuse(key,"stamp","unreachable");
 const written=readFileSync(cacheRefusalPathV1(root),"utf8");
 await eventuallyV1(async()=>(await row())?.worker?.state==="refusing",30000,"the held worker says so");
 const refusing=await row();expect(refusing.headroom).toBe(false);expect(refusing.worker.why).toEqual({code:"no-headroom",en:expected.en,de:expected.de});
 requireRemoteExecutionShapeV1("FleetLoad",await load(),"closed");
 let settled=false;const running=cluster.execute(await cluster.action({arguments:["/bin/sh","-c","exit 0"]})).finally(()=>{settled=true;});
 await Bun.sleep(2500);
 expect(settled,"nobody runs the job while the only worker is held").toBe(false);expect(events).not.toContain("started");
 at=expected.untilMs;
 expect((await running).response.status.code).toBe(0);expect(events).toContain("started");
 expect(readFileSync(cacheRefusalPathV1(root),"utf8"),"asking for the admission used up no probe").toBe(written);
 expect(holds.held(key),"the next lookup is the probe").toBeUndefined();
 expect(JSON.parse(readFileSync(cacheRefusalPathV1(root),"utf8")).holds[key].probeMs).toBe(at);
 controller.abort();await agent.catch(()=>undefined);
},120000);

test("the content client's own pause ends within seconds of the hold ending",async()=>{
 let at=0;const ended=25000;
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,retryAfterCapMilliseconds:2000,busyMilliseconds:20000,now:()=>at,random:()=>1,sleep:async milliseconds=>{at+=milliseconds;},fetch:Object.assign(async()=>at<ended?new Response("Held back\n",{status:503,headers:{"retry-after":"600"}}):new Response(null),{preconnect:fetch.preconnect})});
 for(;at<ended;at+=1000)await content.has("","0".repeat(64)).catch(()=>undefined);
 at=ended+vectors.contentPauseMilliseconds;
 expect(await content.has("","0".repeat(64))).toBe(true);
});
