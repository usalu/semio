import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {testScratchRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import type {StoreGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {runRemoteExecutionAgentV1} from "../../🟦️.ts";
import {createCheckoutTestsV1} from "../../../🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts";
import {checkoutTestUnpinnedStoreV1,createCheckoutTestPinnedStateV1,type CheckoutTestPinnedStorePortV1} from "../../../🚀️offload/🔬️checkout-test/🪢️pinned/🟦️.ts";
import {publishReadyServingV1,readyServingOfV1,readyServingSealedV1} from "../../../🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts";
import {publishReadyPromotedV1,readyPromotedOfV1} from "../../../🛰️sidecar/🚦️ready/🍽️serving/📅️promoted/🟦️.ts";
import {READY_POLICY_V1,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyPortsV1,type ReadyStageV1} from "../../../🛰️sidecar/🚦️ready/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temporary=(label:string)=>{const path=mkdtempSync(join(testScratchRootV1(label),"scratch-"));scratch.push(path);return path;};
const gate={settle:async()=>"ok",open:()=>true} as unknown as StoreGateV1;
const view={host:{version:1,atMs:Date.now()+86_400_000,platform:"darwin",cores:8,totalMegabytes:65536,availableMegabytes:60000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0.5,openFiles:1000,openFilesMaximum:200000,attachedImages:null},grants:[],waiters:[]} as never;
const until=async(holds:()=>boolean)=>{for(const end=Date.now()+40_000;!holds();await Bun.sleep(50))if(Date.now()>end)return false;return true;};
const digest="a".repeat(64);

async function machine(origin:string,fails:boolean=false){
 const root=temporary("upkeep"),store=join(root,"store"),requests:string[]=[],promoted:number[]=[],refused:string[]=[],retired:number[]=[],controller=new AbortController();
 let sealed=false;
 const server=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){
  const path=new URL(request.url).pathname;requests.push(path);
  if(path==="/v1/workers")return Response.json({version:1,id:"w1",heartbeatSeconds:5,pollSeconds:1,leaseSeconds:30,language:"en",cache:{url:"http://127.0.0.1:1",relative:false}});
  if(path.endsWith("/poll")){await Bun.sleep(200);return Response.json({version:1,task:null,cancel:[],known:true});}
  if(path.endsWith("/heartbeat"))return Response.json({version:1,known:true,cancel:[]});
  return path==="/v1/fleet/load"?Response.json({}):new Response(null,{status:204});
 }});
 const written:Promise<unknown>[]=[];
 const checkoutTests=createCheckoutTestsV1({root,replica:{origin,cut:async()=>({revision:"r1"})} as never,repo:"repo",environment:{},
  implementation:{
   behind:()=>sealed?undefined:{sinceMs:Date.now()-1000},
   promote:async()=>{promoted.push(Date.now());if(fails)return{ready:false,detail:"the launcher is older than the checkout"};sealed=true;return{ready:true,detail:""};},
   prove:async()=>({exact:true}) as never,
   observe:()=>sealed?{state:"sealed"}:fails&&promoted.length>0?{state:"failed",atMs:promoted[0]!,detail:"the launcher is older than the checkout"}:undefined,
   checked:async()=>sealed?{ready:true,detail:""}:undefined,
   subscribe:()=>()=>{},
  },
  refused:message=>{refused.push(message);},
  published:verdict=>{written.push(publishReadyServingV1({store,origin,verdict,gate}),publishReadyPromotedV1({store,origin,promotion:{digest,promotedAtMs:promoted[0]??1},behindSinceMs:sealed?null:1,gate}));}});
 const agent=runRemoteExecutionAgentV1({root,environment:{SEMIO_UNIT_CACHE_TOOLCHAIN:"rustc 1.0.0-nightly (abcdef 2026-07-20)\nhost: aarch64-apple-darwin\n",SEMIO_FLEET_ORIGIN:origin},origin,scheduler:`http://127.0.0.1:${server.port}`,concurrency:2,directory:join(root,"work"),sandbox:"isolated-root",materialize:"copy",maximumBlobBytes:1048576,inlineOutputBytes:0,loadIntervalSeconds:1,signal:controller.signal,view:async()=>view,checkoutTests,extraProperties:checkoutTests.properties,collect:async()=>{retired.push(Date.now());}});
 const record=(name:string)=>{try{return JSON.parse(readFileSync(join(store,"v1","origins",origin,name),"utf8")) as unknown;}catch{return undefined;}};
 const stop=async()=>{controller.abort();await agent.catch(()=>undefined);await Promise.all(written);server.stop(true);};
 return{requests,promoted,refused,retired,record,stop,store};
}

test("the Python oracle agrees with the fixture",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.cases);
});

test("a coordinator whose tools are behind renews them without anybody's command, keeps serving.json and promoted.json fresh and takes no work",async()=>{
 const hub=await machine("g1-server");
 try{
  const started=Date.now();
  expect(await until(()=>hub.record("serving.json")!==undefined&&hub.record("promoted.json")!==undefined)).toBe(true);
  expect(Date.now()-started).toBeLessThan(fixture.withinMilliseconds);
  expect(hub.promoted.length).toBeGreaterThan(0);
  expect(readyServingOfV1(hub.record("serving.json"),"g1-server",Date.now())?.reason).toBe("sealed");
  expect(readyPromotedOfV1(hub.record("promoted.json"),"g1-server",Date.now())?.behindSinceMs).toBeNull();
  expect(hub.retired.length).toBeGreaterThan(0);
  await Bun.sleep(1500);
  expect(hub.requests.filter(path=>path!=="/v1/fleet/load")).toEqual([]);
 }finally{await hub.stop();}
},60_000);

test("a promotion that fails on the coordinator is written down as the launcher refusal, as before",async()=>{
 const hub=await machine("g1-server",true);
 try{expect(await until(()=>hub.refused.length>0)).toBe(true);expect(hub.refused[0]).toContain("launcher");}
 finally{await hub.stop();}
},60_000);

test("a worker still registers, heartbeats and publishes its tools as before",async()=>{
 const worker=await machine("g1-m05");
 try{
  const seen=()=>({registered:worker.requests.includes("/v1/workers"),heartbeats:worker.requests.some(path=>path.endsWith("/heartbeat")),published:worker.record("serving.json")!==undefined});
  await until(()=>Object.values(seen()).every(Boolean));
  expect(seen()).toEqual({registered:true,heartbeats:true,published:true});
 }finally{await worker.stop();}
},60_000);

test("a coordinator's record never makes another machine believe that somebody else serves",async()=>{
 const store=temporary("serving"),verdict={serves:true,reason:"sealed" as const,detail:digest,en:"serves",de:"bedient"};
 for(const item of fixture.cases){
  await publishReadyServingV1({store,origin:item.origin,verdict,gate});
  expect([item.origin,await readyServingSealedV1({store,origins:[item.origin],nowMs:Date.now(),gate})]).toEqual([item.origin,item.servesOthers]);
 }
});

test("the coordinator reads its sealed groups without pinning any",async()=>{
 const pins:string[]=[],real:CheckoutTestPinnedStorePortV1={stored:()=>[{digest,door:"d",kernels:["k"]}],needed:()=>["k"],pin:held=>{pins.push(held);return{token:"t",door:"d"};},alive:()=>true,release:()=>{}};
 const previous=createCheckoutTestPinnedStateV1(temporary("pins"),checkoutTestUnpinnedStoreV1("unused",real));
 expect((await previous.previous("cut",new AbortController().signal,undefined,"any"))?.serves).toBe(true);
 expect(pins).toEqual([]);
});

const stage=(name:string):ReadyStageV1=>({name,kind:"repo",arguments:[name],timeoutMilliseconds:1000,inputs:[],bootstrapInput:false});
for(const[name,server,held]of[["the coordinator's readiness loop",true,false],["a worker whose native stage is held",false,true]] as const)test(`a launcher refusal starts no native install on ${name}`,async()=>{
 const stages=["native","workspace"].map(stage),digests=readyDigestsV1({platform:"linux",hash:()=>"c".repeat(64),stages}),calls:string[]=[],controller=new AbortController();
 let state={...emptyReadyStateV1(),stages:Object.fromEntries(digests.stages.map(row=>[row.name,{digest:row.digest,doneMs:1000}]))},nowMs=1_000_000,sleeps=0;
 const ports:ReadyPortsV1={server,stages,now:()=>nowMs,jitter:0,cores:4,
  sleep:async milliseconds=>{nowMs+=milliseconds;await Bun.sleep(1);if(++sleeps>=8)controller.abort();},
  digests:async()=>digests,state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next) as typeof state;}},
  marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:temporary("lease"),owner:"one",now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async row=>{calls.push(row.name);return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:0,peakMegabytes:1,tail:[]};},
  status:{update:()=>{}},say:()=>{},
  holds:()=>held?[{stage:"native",state:"held",code:"held" as never,reason:null,en:"held",de:"angehalten"}]:[],
  launcherRefusal:()=>({atMs:999_500,message:READY_POLICY_V1.staleLauncherPatterns[0]!}),
 };
 await runReadyV1(ports,controller.signal);
 expect(calls).not.toContain("native");
});
