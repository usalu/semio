import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {offloadPlatformV1} from "../../../../🚀️offload/📜️action/🟦️.ts";
import {offloadCommandPlatformV1} from "../../../../🚀️offload/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestPlatformV1} from "../../../../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {COMMAND_POLICY_V1} from "../../../../🚀️offload/🧰️command/📐️policy/🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1,REMOTE_OPERATION_PROPERTY_V1} from "../../../../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import offloadSchema from "../../../../🚀️offload/🧬️schema/🔣️.json" with {type:"json"};
import retainedSchema from "../../../../../🦀️test-rust/📸️retained/🚚️transport/🔣️.json" with {type:"json"};
import {placementHasHeadroomV1,placementIdleCountV1,placementKeyV1,placementRequiredV1,placementServesV1,type PlacementOperationV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../🟦️.ts";
import {remoteExecutionActionMegabytesV1} from "../../../../🌡️load/🟦️.ts";
import {placementStandingPinClauseV1,placementStandingTextV1,placementStandingV1} from "../🟦️.ts";
import {remoteExecutionPlatformMatchesV1,type RemoteExecutionPropertyV1} from "../../../../🟦️.ts";

/** 🗣️ Contract: the standing of the fleet for one action names, for every worker, whether identity, platform or room excludes it; the pin of one attempt never lowers the count of compatible workers; and an independent Python derivation of the states agrees on 600 random fleets. */
const here=import.meta.dir,TOOLCHAINS=["aaaaaaaaaaaaaaaa","bbbbbbbbbbbbbbbb"],ORIGINS=Array.from({length:10},(_,index)=>`g1-m${String(index+1).padStart(2,"0")}`);

function random(seed:number):()=>number{let state=seed>>>0;return ()=>{state=(state*1664525+1013904223)>>>0;return state/4294967296;};}

type Case={now:number;workers:PlacementWorkerV1[];table:Record<string,RemoteExecutionLoadEntryV1>;operation:{platform:RemoteExecutionPropertyV1[];tried:string[];requester:string|null}};

function entry(origin:string,rand:()=>number,toolchain:string):RemoteExecutionLoadEntryV1{
 const pressure=(["normal","normal","warn","critical"] as const)[Math.floor(rand()*4)]!;
 return {report:{version:1,origin,platform:{key:`macos-arm64-${toolchain}`,os:"macos",arch:"arm64",toolchain,target:"aarch64-apple-darwin"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure,freeMegabytes:Math.floor(rand()*16000),load:1,headroom:pressure!=="critical"&&rand()<0.8,wallMs:0,worker:{state:"idle",concurrency:2,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}} as RemoteExecutionLoadEntryV1["report"],receivedAtMs:1_000_000,offloadedIn:0,offloadedOut:0,refused:0};
}

function generated(seed:number):Case{
 const rand=random(seed),now=1_000_000,workers:PlacementWorkerV1[]=[],table:Record<string,RemoteExecutionLoadEntryV1>={},count=1+Math.floor(rand()*9);
 for(let index=0;index<count;index++){
  const origin=ORIGINS[index]!,toolchain=TOOLCHAINS[rand()<0.8?0:1]!,concurrency=1+Math.floor(rand()*3);
  workers.push({id:`w${index}`,name:`host-${index}`,origin,properties:[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"},{name:"semio-toolchain",value:toolchain},{name:"semio-target",value:"aarch64-apple-darwin"},{name:"semio-pin",value:origin},...["tools","doctor","test"].filter(()=>rand()<0.7).map(value=>({name:"semio-operation",value})),...rand()<0.25?[{name:"semio-serving",value:"recovery"},...rand()<0.5?[{name:"semio-implementation",value:"aa"}]:[]]:[]],concurrency,running:Math.floor(rand()*(concurrency+1)),waiting:true,draining:rand()<0.08,refusedUntilMs:rand()<0.1?now+7000:0,committedMegabytes:rand()<0.3?Math.floor(rand()*6000):0,...rand()<0.15?{cooldowns:[{untilMs:now+3000,peakMegabytes:Math.floor(rand()*8000)}]}:{}});
  if(rand()<0.85)table[origin]=entry(origin,rand,toolchain);
 }
 workers.forEach((worker,index)=>{workers[index]={...worker,properties:[...worker.properties,{name:"semio-offload-format",value:"argv-1"},{name:"semio-offload-format",value:"command-1"},{name:"semio-offload-format",value:"other"},{name:"semio-checkout-test",value:"1"},{name:"semio-retained-rust-worker",value:"1"}]};});
 const platform:RemoteExecutionPropertyV1[]=[];
 if(rand()<0.5)platform.push({name:"semio-toolchain",value:TOOLCHAINS[Math.floor(rand()*2)]!});
 if(rand()<0.4)platform.push({name:"semio-offload",value:"if-idle"});
 if(rand()<0.4)platform.push({name:"semio-peak-mb",value:String(1024+Math.floor(rand()*8000))});
 if(rand()<0.6)platform.push({name:"semio-pin",value:ORIGINS[Math.floor(rand()*10)]!});
 if(rand()<0.4)platform.push({name:"semio-implementation",value:["aa","bb"][Math.floor(rand()*2)]!});
 if(rand()<0.6)platform.push({name:"semio-operation",value:["tools","doctor","test"][Math.floor(rand()*3)]!});
 if(rand()<0.5)platform.push({name:"semio-offload-format",value:["argv-1","command-1","other"][Math.floor(rand()*3)]!});
 if(rand()<0.25)platform.push({name:["semio-checkout-test","semio-retained-rust-worker"][Math.floor(rand()*2)]!,value:"1"});
 const requester=rand()<0.7?ORIGINS[Math.floor(rand()*count)]!:null;
 return {now,workers,table,operation:{platform,tried:ORIGINS.filter(()=>rand()<0.1),requester}};
}

const operationOf=(value:Case):PlacementOperationV1=>({id:"x",platform:value.operation.platform,tried:new Set(value.operation.tried),requester:value.operation.requester??undefined,peakMegabytes:Number(value.operation.platform.find(row=>row.name==="semio-peak-mb")?.value??0)});

test("the pin of one attempt never lowers the compatible count: the same fleet counts the same compatible workers pinned or not, and the pinned machine is named",()=>{
 for(let seed=1;seed<=600;seed++){
  const value=generated(seed),pinned=operationOf(value),free:PlacementOperationV1={...pinned,platform:pinned.platform.filter(row=>row.name!=="semio-pin")},get={get:(origin:string)=>value.table[origin]};
  const withPin=placementStandingV1(pinned,value.workers,get,value.now),without=placementStandingV1(free,value.workers,get,value.now);
  expect(withPin.compatible,`seed ${seed}`).toBe(without.compatible);expect(withPin.headroom,`seed ${seed}`).toBe(without.headroom);expect(withPin.fit,`seed ${seed}`).toBe(without.fit);
  expect(without.pin,`seed ${seed}`).toBeUndefined();expect(withPin.pin,`seed ${seed}`).toBe(pinned.platform.find(row=>row.name==="semio-pin")?.value);
  expect(without.fit,`seed ${seed}: the unpinned fit is the candidate count of the decision`).toBe(placementIdleCountV1(free,value.workers,get,value.now).candidates);
  expect(without.compatible,`seed ${seed}: unpinned, compatible is the count of the decision`).toBe(placementIdleCountV1(free,value.workers,get,value.now).compatible);
 }
});

test("a worker is open exactly when it is not tried, not the requester, fits the platform (the pin left out), serves the action and has headroom, and every worker has one row",()=>{
 for(let seed=1;seed<=600;seed++){
  const value=generated(seed),operation=operationOf(value),get={get:(origin:string)=>value.table[origin]},standing=placementStandingV1(operation,value.workers,get,value.now),required=placementRequiredV1(operation.platform,operation.requester===undefined?undefined:value.table[operation.requester]).filter(row=>row.name!=="semio-pin");
  for(const worker of value.workers){
   const key=placementKeyV1(worker),open=!operation.tried.has(key)&&key!==operation.requester&&remoteExecutionPlatformMatchesV1(required,worker.properties)&&placementServesV1(operation.platform,worker.properties)&&placementHasHeadroomV1(worker,value.table[worker.origin],value.now,operation.peakMegabytes??0,undefined,operation.platform);
   expect(standing.rows.find(row=>row.key===key)?.state==="open",`seed ${seed} ${key}`).toBe(open);
  }
  expect(standing.rows.filter(row=>row.state!=="absent").length,`seed ${seed}`).toBe(value.workers.length);
  for(const row of standing.rows)expect(row.why,`seed ${seed}`).toContain(" / ");
 }
});

test("an independent Python derivation gives the same states, platform gaps, what a recovery-only worker takes, counts and pin on 600 random fleets",()=>{
 const states=new Set<string>();
 const cases=Array.from({length:600},(_,index)=>generated(20_000+index)),run=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"..","..","..","..","🚀️offload","🛰️remote-operation","🧬️schema","🔣️.json"),String(remoteExecutionActionMegabytesV1())],{input:JSON.stringify(cases),encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as {workers:number;compatible:number;headroom:number;fit:number;pin:string|null;rows:[string,string,string|null][]}[];
 cases.forEach((value,index)=>{
  const standing=placementStandingV1(operationOf(value),value.workers,{get:origin=>value.table[origin]},value.now),want=expected[index]!;
  expect(standing.workers,`case ${index}`).toBe(want.workers);expect(standing.compatible,`case ${index}`).toBe(want.compatible);expect(standing.headroom,`case ${index}`).toBe(want.headroom);expect(standing.fit,`case ${index}`).toBe(want.fit);expect(standing.pin??null,`case ${index}`).toBe(want.pin);
  expect(standing.rows.map(row=>[row.key,row.state]),`case ${index}`).toEqual(want.rows.map(row=>[row[0],row[1]]));for(const row of standing.rows)states.add(row.state);
  standing.rows.forEach((row,at)=>{const missing=want.rows[at]![2];if(missing!==null){expect(row.why,`case ${index} ${row.key}`).toContain(`lacks ${missing}=`);expect(row.why).toContain(`bietet ${missing}=`);}});
 });
 expect(states,"the random fleets reach a recovery-only worker").toContain("not-serving");
});

test("the real shape of the evidence: 15 workers of one toolchain, the asker, a pin on a busy machine: 14 are compatible, the pinned one is named, every worker has a reason in English and German",()=>{
 const T="aaaaaaaaaaaaaaaa",properties=(origin:string)=>[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"},{name:"semio-toolchain",value:T},{name:"semio-target",value:"aarch64-apple-darwin"},{name:"semio-pin",value:origin}];
 const origins=Array.from({length:15},(_,index)=>`g1-m${String(index+1).padStart(2,"0")}`),workers:PlacementWorkerV1[]=origins.map((origin,index)=>({id:origin,name:origin,origin,properties:properties(origin),concurrency:2,running:index===1?2:0,waiting:true,draining:false,refusedUntilMs:0}));
 const table:Record<string,RemoteExecutionLoadEntryV1>={};
 for(const [index,origin] of origins.entries()){const base=entry(origin,random(index+1),T);table[origin]={...base,report:{...base.report,pressure:"normal",headroom:true,freeMegabytes:index>=10?9000:300}};}
 const operation:PlacementOperationV1={id:"gate",platform:[{name:"semio-pin",value:"g1-m02"}],tried:new Set(),requester:"g1-m15",peakMegabytes:6144},standing=placementStandingV1(operation,workers,{get:origin=>table[origin]},1_000_000);
 expect(standing).toMatchObject({workers:15,compatible:14,headroom:5,fit:4,pin:"g1-m02"});
 const text=placementStandingTextV1(standing);
 expect(text).toContain("g1-m02: all 2 action slots are taken / alle 2 Aktionsplätze sind belegt");expect(text).toContain("g1-m15: is the worker of the machine that asks");
 expect(text).toContain("300 MB are free in its capacity ledger above the machine floor, the action needs 6144 MB / 300 MB sind in seinem Kapazitätsbuch über der Maschinenreserve frei, die Aktion braucht 6144 MB");expect(text).toContain("g1-m11, g1-m12, g1-m13, g1-m14: has room / hat Platz");
 for(const origin of origins)expect(text,origin).toContain(origin);
});

test("another toolchain build names what it lacks and offers, a pinned origin without a worker is absent, and a long list is cut with a count of the rest",()=>{
 const worker=(origin:string,toolchain:string):PlacementWorkerV1=>({id:origin,name:origin,origin,properties:[{name:"semio-toolchain",value:toolchain}],concurrency:1,running:0,waiting:true,draining:false,refusedUntilMs:0});
 const operation:PlacementOperationV1={id:"u",platform:[{name:"semio-toolchain",value:"aaaaaaaaaaaaaaaa"},{name:"semio-pin",value:"g1-m10"}],tried:new Set(["g1-m03"]),requester:undefined},none={get:()=>undefined};
 const standing=placementStandingV1(operation,[worker("g1-m01","aaaaaaaaaaaaaaaa"),worker("g1-m02","bbbbbbbbbbbbbbbb"),worker("g1-m03","aaaaaaaaaaaaaaaa")],none,1_000_000);
 expect(standing.rows).toEqual([{key:"g1-m01",state:"open",why:"has room / hat Platz"},{key:"g1-m02",state:"platform",why:"lacks semio-toolchain=aaaaaaaaaaaaaaaa (offers bbbbbbbbbbbbbbbb) / bietet semio-toolchain=aaaaaaaaaaaaaaaa nicht (hat bbbbbbbbbbbbbbbb)"},{key:"g1-m03",state:"tried",why:"refused or failed this action before / hat diese Aktion schon abgelehnt oder verfehlt"},{key:"g1-m10",state:"absent",why:"is pinned but has no registered worker / ist fixiert, hat aber keinen angemeldeten Worker"}]);
 expect(standing.compatible).toBe(1);
 const cut=placementStandingTextV1(standing,100);expect(cut).toContain("g1-m01: has room");expect(cut).toMatch(/; 3 more worker\(s\) \/ 3 weitere\(r\) Worker$/u);
});

test("a worker that serves only recovery takes tools setup and doctor and declines test-file with not-serving in both languages, and the placement agrees",()=>{
 const properties=[{name:"Arch",value:"arm64"},{name:"semio-operation",value:"tools"},{name:"semio-operation",value:"doctor"},{name:"semio-operation",value:"test"},{name:"semio-serving",value:"recovery"}],worker:PlacementWorkerV1={id:"w",name:"g1-m11",origin:"g1-m11",properties,concurrency:2,running:0,waiting:true,draining:false,refusedUntilMs:0};
 const base=entry("g1-m11",random(3),"aaaaaaaaaaaaaaaa"),table={"g1-m11":{...base,report:{...base.report,pressure:"normal" as const,headroom:true,freeMegabytes:9000,need:{admits:true,availableMegabytes:9000,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]}}}};
 const stand=(capability:string)=>placementStandingV1({id:capability,platform:[{name:"semio-operation",value:capability},{name:"semio-pin",value:"g1-m11"}],tried:new Set(),requester:undefined},[worker],{get:origin=>table[origin as "g1-m11"]},1_000_000);
 for(const capability of["tools","doctor"]){expect(stand(capability).rows[0]!.state,capability).toBe("open");expect(placementIdleCountV1({id:"x",platform:[{name:"semio-operation",value:capability}],tried:new Set(),requester:undefined},[worker],{get:origin=>table[origin as "g1-m11"]},1_000_000).candidates).toBe(1);}
 const refused=stand("test");
 expect(refused.rows[0]).toMatchObject({state:"not-serving"});expect(refused.compatible).toBe(0);
 expect(refused.rows[0]!.why).toContain("serves only recovery operations");expect(refused.rows[0]!.why).toContain("nur Erholungsoperationen");
 expect(placementStandingPinClauseV1(refused)).toBe("g1-m11 excluded by not-serving");
 expect(placementIdleCountV1({id:"x",platform:[{name:"semio-operation",value:"test"}],tried:new Set(),requester:undefined},[worker],{get:origin=>table[origin as "g1-m11"]},1_000_000).candidates).toBe(0);
});

test("a worker that is being promoted takes declared compiler and command actions and waits with everything that runs from its checkout",()=>{
 const recovering=[{name:"semio-serving",value:"recovery"}],host=[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"}],toolchain={commit:"a".repeat(40),host:"aarch64-apple-darwin",digest:"a".repeat(16),targets:[]};
 const unit=offloadPlatformV1(host,toolchain,undefined,"g1-server",1024),command=offloadCommandPlatformV1(host,{name:"node",digest:"b".repeat(64)},"g1-server",2048);
 for(const platform of[unit,command])expect(placementServesV1(platform,recovering),JSON.stringify(platform)).toBe(true);
 const sealed=[checkoutTestPlatformV1(host,"g1-server"),[...checkoutTestPlatformV1(host,"g1-server"),{name:"semio-operation",value:"test"}],[...unit,{name:"semio-retained-rust-worker",value:"retained-rust-1"}],[...unit,{name:"semio-checkout-test",value:"1"}],[...command,{name:"semio-operation",value:"typecheck"}],host,[...host,{name:"semio-offload-format",value:"argv-2"}]];
 for(const platform of sealed)expect(placementServesV1(platform,recovering),JSON.stringify(platform)).toBe(false);
 expect(placementServesV1([...checkoutTestPlatformV1(host,"g1-server"),{name:"semio-operation",value:"tools"}],recovering)).toBe(true);
 expect([...REMOTE_OPERATION_POLICY_V1.recovery.plain.values]).toEqual([offloadSchema.policy.property.formatValue,COMMAND_POLICY_V1.property.formatValue]);
 expect(REMOTE_OPERATION_POLICY_V1.recovery.plain.property).toBe(offloadSchema.policy.property.format);
 expect([...REMOTE_OPERATION_POLICY_V1.recovery.plain.sealed].sort()).toEqual([CHECKOUT_TEST_POLICY_V1.property.format,REMOTE_OPERATION_PROPERTY_V1,retainedSchema.property].sort());
});

test("a recovering worker takes a job from a requester whose sealed implementation it holds, and no other",()=>{
 const host=[{name:"Arch",value:"arm64"}],held="a".repeat(64),other="b".repeat(64),worker=[{name:"semio-serving",value:"recovery"},{name:"semio-implementation",value:held}];
 const job=(digest?:string)=>[...checkoutTestPlatformV1(host,"g1-server",undefined,undefined,undefined,false,digest)];
 expect(placementServesV1(job(held),worker)).toBe(true);
 expect(placementServesV1(job(other),worker)).toBe(false);
 expect(placementServesV1(job(),worker)).toBe(false);
 expect(placementRequiredV1(job(held),undefined).map(row=>row.name)).not.toContain("semio-implementation");
 expect(REMOTE_OPERATION_POLICY_V1.recovery.implementation).toBe("semio-implementation");
});
