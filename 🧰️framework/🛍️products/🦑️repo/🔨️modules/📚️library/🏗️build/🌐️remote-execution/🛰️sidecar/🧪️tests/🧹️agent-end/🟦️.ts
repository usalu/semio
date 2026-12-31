/** 🧹️ Contract: the build agent ends cleanly in every way it can end. Each scenario of the fixture runs the real `runAgent` in a test process of its own, because the harness replaces the services of the machine by stand-ins that would otherwise leak into other tests.
 * @see ./🎭️harness.ts */
import {afterEach,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runRemoteExecutionAgentV1} from "../../../🛰️agent/🟦️.ts";
import {eventuallyV1,startClusterV1,type ClusterV1} from "../../../🧪️tests/🧰️cluster/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

for(const scenario of fixture.scenarios)test(`the agent ends cleanly: ${scenario.name}`,async()=>{
 const child=Bun.spawn([process.execPath,"test",join(import.meta.dir,"🎭️harness.ts")],{env:{...process.env,SEMIO_AGENT_SCENARIO:scenario.name} as Record<string,string>,stdout:"pipe",stderr:"pipe",timeout:150_000});
 const [status,output,errors]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 expect(status,`${output}\n${errors}`).toBe(0);
},180_000);

let cluster:ClusterV1|undefined;const scratch:string[]=[];
afterEach(async()=>{await cluster?.stop().catch(()=>{});cluster=undefined;for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`agent-end-${label}-`));scratch.push(path);return path;};

for(const [moment,delay,queued] of [["at once",0,true],["50 ms after",50,false]] as const)test(`a worker that is told to drain ${moment} its start takes it over, accepts no work and ends by itself`,async()=>{
 cluster=await startClusterV1({workers:0,root:temporary("cluster"),scheduler:{refusalCooldownSeconds:1}});
 const root=temporary("agent"),controller=new AbortController(),drain=new AbortController();
 const host={version:1,atMs:Date.now()+86_400_000,platform:"darwin",cores:8,totalMegabytes:65536,availableMegabytes:60000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null};
 if(queued)void cluster.execute(await cluster.action({arguments:["/bin/sh","-c","echo done > out.txt"],outputPaths:["out.txt"]})).catch(()=>undefined);
 let ended=false,most=0;
 const agent=runRemoteExecutionAgentV1({root,environment:{SEMIO_UNIT_CACHE_TOOLCHAIN:"rustc 1.0.0-nightly (abcdef 2026-07-20)\nhost: aarch64-apple-darwin\n",SEMIO_FLEET_ORIGIN:"g1-ending"},origin:"g1-ending",scheduler:cluster.server.workerUrl,concurrency:2,directory:join(root,"work"),sandbox:"isolated-root",materialize:"copy",maximumBlobBytes:1048576,inlineOutputBytes:0,loadIntervalSeconds:1,signal:controller.signal,drain:drain.signal,view:async()=>({host,grants:[],waiters:[]}) as never,admitRetryMilliseconds:300,actions:"any",unconfinedForTests:true,network:"deny",confinement:"best-effort",onRunning:running=>{most=Math.max(most,running);}}).then(()=>{ended=true;});
 try{
  if(delay>0)await Bun.sleep(delay);
  drain.abort();
  await eventuallyV1(()=>ended,20_000,"the worker ends by itself");
  expect(most).toBe(0);
 }finally{controller.abort();await agent;}
},90_000);

