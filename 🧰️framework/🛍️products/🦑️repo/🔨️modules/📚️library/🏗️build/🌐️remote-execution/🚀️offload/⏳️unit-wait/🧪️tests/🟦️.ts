import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {remoteExecutionHostPropertiesV1} from "../../../🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {offloadCountersDirectoryV1} from "../../📊️counters/🟦️.ts";
import {createTestCheckoutV1,testRustEnvironmentV1} from "../../🧪️tests/🧰️workspace/🟦️.ts";
import {detectWorkerRustcV1,offloadRustcUnitV1,type OffloadPortsV1} from "../../🟦️.ts";
import {countSmallUnitKeptV1,countSmallUnitWaitV1,foldUnitWaitsV1,publishUnitWaitsV1,readSmallUnitWaitsV1,recordUnitWaitV1,type UnitWaitRecordV1} from "../📒️record/🟦️.ts";
import {announceUnitWaitV1,openWorkerHasRoomV1,unitWaitForWorkerMillisecondsV1,unitTooSmallToSendV1,unitWaitLineV1,UNIT_WAIT_FOR_WORKER_V1,type UnitWaitClockV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const DAY=86400000,NOON=Date.UTC(2026,11,30,12),scratch=(label:string):string=>realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),`unit-wait-${label}-`)));
const falseClock=():UnitWaitClockV1&{advance:(milliseconds:number)=>void;waiting:()=>number}=>{
 let now=NOON;const calls=new Set<{every:number;next:number;call:()=>void}>();
 return{now:()=>now,every:(every,call)=>{const row={every,next:now+every,call};calls.add(row);return()=>{calls.delete(row);};},waiting:()=>calls.size,
  advance(milliseconds){for(const end=now+milliseconds;;){const due=[...calls].reduce<number>((least,row)=>Math.min(least,row.next),Infinity);if(due>end){now=end;return;}now=due;for(const row of [...calls])if(row.next===due&&calls.has(row)){row.next+=row.every;row.call();}}}};
};

test("the limit follows the home time between floor and cap and the day sums are exact, equal to an independent Python computation",()=>{
 const records=vectors.records as unknown as Omit<UnitWaitRecordV1,"atMs"|"crate">[],text=records.map(row=>JSON.stringify({atMs:NOON,crate:"c",...row})).join("\n")+"\n{\"way\":\"wor",folded=foldUnitWaitsV1("2026-12-30",text),limits=vectors.limits.map(row=>unitWaitForWorkerMillisecondsV1(row.homeMs??undefined));
 expect(limits).toEqual(vectors.limits.map(row=>row.expected));expect(folded.worker.buckets).toEqual([2,1,0,0,0]);expect(folded.home.buckets).toEqual([1,0,2,0,1]);
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8",input:JSON.stringify({policy:UNIT_WAIT_FOR_WORKER_V1,limits:vectors.limits,records})});
 if(python.error===undefined)expect(JSON.parse(python.stdout),python.stderr).toEqual({limits,worker:folded.worker,home:folded.home});
});

test("only an open worker that can take the unit and does not refuse for memory has room",()=>{
 const worker=(origin:string,extra:object={})=>({origin,properties:[{name:"os",value:"a"}],concurrency:4,running:0,draining:false,...extra}),room=(...workers:ReturnType<typeof worker>[])=>openWorkerHasRoomV1({own:"me",workers},[{name:"os",value:"a"}]);
 expect(room(worker("w1",{draining:true}),worker("w2",{headroom:false}),worker("me"),worker("w3",{properties:[{name:"os",value:"b"}]}))).toBe(false);
 expect(room(worker("w1",{draining:true}),worker("w2"))).toBe(true);expect(room()).toBe(false);
});

test("two hundred units that wait at once give one line, then at most one every thirty seconds, and none once they have ended",()=>{
 const root=scratch("board"),clock=falseClock(),said:string[]=[];try{
  const ends=Array.from({length:200},(_,index)=>announceUnitWaitV1({root,lane:"lane/one",limitMilliseconds:15000+index*200,say:line=>said.push(line),clock}));
  clock.advance(4999);expect(said).toEqual([]);clock.advance(2);expect(said.length).toBe(1);
  expect(said[0]).toStartWith("200 units wait for a free worker, the longest for 5 s; without one they compile here, the first in 10 s, the last in 50 s / 200 Einheiten warten");
  clock.advance(29000);expect(said.length).toBe(1);clock.advance(1500);expect(said.length).toBe(2);
  for(const end of ends)end();ends[0]!();clock.advance(120000);expect(said.length).toBe(2);expect(clock.waiting()).toBe(0);
  expect(readdirSync(join(root,"x","waiting","lane_one")).filter(name=>!name.startsWith("said-"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("each build has its own line, a row of a process that died is dropped, and one waiting unit is named as one",()=>{
 const root=scratch("lanes"),clock=falseClock(),said:string[]=[],board=join(root,"x","waiting","a");try{
  mkdirSync(board,{recursive:true});writeFileSync(join(board,"unit-1-dead"),JSON.stringify({sinceMs:NOON-600000,untilMs:NOON-540000}));
  const ends=["a","b"].map(lane=>announceUnitWaitV1({root,lane,limitMilliseconds:15000,say:line=>said.push(lane+": "+line),clock}));clock.advance(6000);for(const end of ends)end();
  expect(said.length).toBe(2);expect(said[0]).toStartWith("a: 1 unit has waited 5 s for a free worker; without one it compiles here in 10 s / 1 Einheit wartet");expect(readdirSync(board).includes("unit-1-dead")).toBe(false);
  for(const text of Object.values(unitWaitLineV1([{sinceMs:0,untilMs:1}],9)))expect(text).not.toMatch(/[{}]/u);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a day ends at its size, old days go, and the folded days are published whole",()=>{
 const root=scratch("record"),store=join(root,"store"),waits=join(offloadCountersDirectoryV1(root),"waits"),row=(atMs:number):UnitWaitRecordV1=>({atMs,crate:"c".repeat(300),way:"home",waitedMs:15000,limitMs:15000,reason:"queue-timeout"});try{
  for(let day=0;day<12;day++)recordUnitWaitV1(root,row(NOON-(11-day)*DAY));expect(readdirSync(waits).length).toBe(UNIT_WAIT_FOR_WORKER_V1.record.days);
  const today=join(waits,"2026-12-30.jsonl");writeFileSync(today,readFileSync(today,"utf8").repeat(1).padEnd(UNIT_WAIT_FOR_WORKER_V1.record.maximumBytes-10,"\n"));for(let index=0;index<5;index++)recordUnitWaitV1(root,row(NOON));expect(statSync(today).size).toBeLessThanOrEqual(UNIT_WAIT_FOR_WORKER_V1.record.maximumBytes);
  expect(publishUnitWaitsV1({workspace:root,store,origin:"w1"})).toBe(false);mkdirSync(join(store,"v1","origins","w1"),{recursive:true});expect(publishUnitWaitsV1({workspace:root,store,origin:"w1",now:()=>NOON})).toBe(true);
  const published=JSON.parse(readFileSync(join(store,"v1","origins","w1","unit-waits.json"),"utf8"));expect(published.days.length).toBe(8);expect(published.days.at(-1)).toMatchObject({day:"2026-12-30",full:true,home:{count:1,buckets:[0,1,0,0,0]}});expect(readdirSync(join(store,"v1","origins","w1"))).toEqual(["unit-waits.json"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("only a unit with a record below the bound is too small to send, and its wait at home is counted by bucket for the kept days",()=>{
 const bound=UNIT_WAIT_FOR_WORKER_V1.small.belowMilliseconds,root=scratch("small"),store=join(root,"store"),count=(homeMs:number|undefined,slotMs:number,ranMs:number,runMs:number|undefined,atMs=NOON):void=>countSmallUnitWaitV1(root,{atMs,homeMs,slotMs,ranMs,runMs});try{
  expect([undefined,Number.NaN,-1,0,bound-1,bound].map(unitTooSmallToSendV1)).toEqual([false,false,false,true,true,false]);
  count(900,0,1000,900);count(900,400,1000,900);count(900,0,8000,900);count(900,500000,1000,900);count(undefined,9000,1000,900);count(bound,9000,1000,900);count(900,9000,1000,undefined);
  const counts=readSmallUnitWaitsV1(root,"2026-12-30")!;expect(counts.length).toBe(UNIT_WAIT_FOR_WORKER_V1.small.bucketSeconds.length+1);expect(counts.reduce((sum,value)=>sum+value,0)).toBe(4);expect([counts[0],counts[1],counts[5],counts.at(-1)]).toEqual([1,1,1,1]);
  for(let day=1;day<12;day++)count(900,0,1000,900,NOON+day*DAY);for(let unit=0;unit<3;unit++)countSmallUnitKeptV1(root,NOON+11*DAY);expect(readdirSync(join(offloadCountersDirectoryV1(root),"waits","small")).length).toBe(UNIT_WAIT_FOR_WORKER_V1.record.days);
  mkdirSync(join(store,"v1","origins","w1"),{recursive:true});expect(publishUnitWaitsV1({workspace:root,store,origin:"w1"})).toBe(true);const published=JSON.parse(readFileSync(join(store,"v1","origins","w1","unit-waits.json"),"utf8"));expect(published.days.length).toBe(8);expect(published.days.at(-1).small[0]).toBe(1);expect(published.days.map((day:{kept:number})=>day.kept)).toEqual([0,0,0,0,0,0,0,3]);expect(published.smallBucketSeconds).toEqual(UNIT_WAIT_FOR_WORKER_V1.small.bucketSeconds);
 }finally{rmSync(root,{recursive:true,force:true});}
});

type Execute=NonNullable<OffloadPortsV1["execute"]>;
const compiled=(status:number)=>({kind:"done",cached:false,origin:"g1-m02",actionResult:{output_files:[],output_directories:[],output_symlinks:[],exit_code:status,stdout_raw:new Uint8Array(0),stderr_raw:new TextEncoder().encode(JSON.stringify({"$message_type":"diagnostic",message:"x",code:null,level:"error",spans:[],children:[],rendered:"error: x"})+"\n"),execution_metadata:{}}} as unknown as Awaited<ReturnType<Execute>>);
const unit=async(label:string,use:(run:(ports:Partial<OffloadPortsV1>,extra?:object)=>ReturnType<typeof offloadRustcUnitV1>,world:{root:string;environment:Record<string,string>;properties:readonly Readonly<{name:string;value:string}>[];clock:ReturnType<typeof falseClock>;said:string[];cost:(milliseconds:number)=>void;records:()=>UnitWaitRecordV1[]})=>Promise<void>):Promise<void>=>{
 const checkout=createTestCheckoutV1(label);checkout.crate("c","pub fn c()->u32{1}\n");
 const root=scratch(label),clock=falseClock(),said:string[]=[],environment=testRustEnvironmentV1(checkout.environment("c")),offer=detectWorkerRustcV1(checkout.root,environment,["rustc"])!,properties=[...remoteExecutionHostPropertiesV1(),...offer.properties,{name:"semio-toolchain",value:offer.toolchain.digest},{name:"semio-target",value:offer.toolchain.host}];
 const content=new Proxy({},{get:(_target,name)=>name==="then"?undefined:async()=>name==="missing"?[]:undefined}) as RemoteExecutionContentV1,worker={origin:"g1-m02",properties,concurrency:4,running:0,draining:false};
 try{await use((ports,extra={})=>offloadRustcUnitV1({args:checkout.arguments("c"),environment,cwd:checkout.root,root,lane:"l",crate:"c",key:"a".repeat(64),compiler:["rustc"],queue:true,ports:{content,endpoint:"grpc://127.0.0.1:1",token:"t",instance:"main",workers:{own:"me",workers:[worker]},clock,say:line=>said.push(line),waits:root,...ports},...extra}),{root,environment,properties,clock,said,cost:milliseconds=>{mkdirSync(join(root,"c"),{recursive:true});writeFileSync(join(root,"c","c"),String(milliseconds));},records:()=>{try{return readFileSync(join(offloadCountersDirectoryV1(root),"waits","2026-12-30.jsonl"),"utf8").trim().split("\n").map(line=>JSON.parse(line) as UnitWaitRecordV1);}catch{return[];}}});}
 finally{rmSync(root,{recursive:true,force:true});rmSync(checkout.base,{recursive:true,force:true});}
};

test("a unit gives up when its own home time is over, says so while it waits and compiles here; without a record it waits fifteen seconds",async()=>{
 await unit("gives-up",async(run,world)=>{
  const limits:(number|undefined)[]=[],execute:Execute=async input=>{limits.push(input.queueMilliseconds,input.waitingMilliseconds);input.onStage?.("QUEUED");world.clock.advance(input.queueMilliseconds!);return{kind:"declined",reason:"queue-timeout",detail:"queue"} as Awaited<ReturnType<Execute>>;};
  expect(await run({execute})).toMatchObject({kind:"local",reason:"queue-timeout"});world.cost(22700);expect(await run({execute})).toMatchObject({kind:"local",reason:"queue-timeout"});world.cost(600000);expect(await run({execute})).toMatchObject({kind:"local",reason:"queue-timeout"});
  expect(limits).toEqual([15000,15000,22700,22700,60000,60000]);expect(world.said.length).toBe(4);expect(world.said[0]).toContain("1 Einheit wartet seit 5 s");expect(world.clock.waiting()).toBe(0);
  expect(world.records()).toMatchObject([{way:"home",waitedMs:15000,limitMs:15000,reason:"queue-timeout"},{way:"home",waitedMs:22700,limitMs:22700,homeMs:22700},{way:"home",waitedMs:60000,limitMs:60000,homeMs:600000}]);
 });
},60000);

test("a unit that gets a worker in time stops waiting and is recorded with both times",async()=>{
 await unit("in-time",async(run,world)=>{
  const execute:Execute=async input=>{input.onStage?.("QUEUED");world.clock.advance(6000);input.onStage?.("EXECUTING");world.clock.advance(2000);return compiled(1);};
  world.cost(20000);expect(await run({execute})).toMatchObject({kind:"done",status:1});
  expect(world.said.length).toBe(1);expect(world.clock.waiting()).toBe(0);expect(world.records()).toMatchObject([{way:"worker",waitedMs:6000,limitMs:20000,homeMs:20000,workerMs:8000}]);
 });
},60000);

test("the rounds of one unit share one limit",async()=>{
 await unit("rounds",async(run,world)=>{
  const limits:(number|undefined)[]=[],execute:Execute=async input=>{limits.push(input.queueMilliseconds);input.onStage?.("QUEUED");world.clock.advance(6000);input.onStage?.("EXECUTING");world.clock.advance(90000);return{kind:"declined",reason:"infrastructure",detail:"operation lost"} as Awaited<ReturnType<Execute>>;};
  expect((await run({execute})).kind).toBe("local");expect(limits.length).toBeGreaterThan(1);expect(limits).toEqual(limits.map((_,round)=>15000-6000*round));
  expect(world.clock.waiting()).toBe(0);expect(world.records()).toMatchObject([{way:"home",waitedMs:6000*limits.length,limitMs:15000,reason:"infrastructure"}]);
 });
},60000);

test("no open worker with room means no wait and nothing is sent; pinned, fleet-only and too large units keep their own rule",async()=>{
 await unit("no-room",async(run,world)=>{
  const waits:unknown[]=[],execute:Execute=async input=>{waits.push([input.queueMilliseconds!==undefined,input.waitingMilliseconds]);return compiled(1);},busy={origin:"g1-m02",properties:[...world.properties,{name:"semio-pin",value:"g1-m02"},{name:"semio-origin",value:"g1-m02"}],concurrency:4,running:0,draining:false,headroom:false},workers={own:"me",workers:[busy,{origin:"g1-m03",properties:world.properties,concurrency:4,running:0,draining:true}]};
  expect(await run({execute,workers})).toMatchObject({kind:"local",reason:"no-idle-machine",detail:"no open worker has room"});expect(waits).toEqual([]);expect(world.records()).toMatchObject([{way:"home",waitedMs:0,reason:"no-room"}]);
  for(const extra of [{environment:{...world.environment,SEMIO_BUILD_PASS_PLACEMENT:"fleet-only"}},{environment:{...world.environment,SEMIO_OFFLOAD:"pin:g1-m02"}},{beyondHost:{report:()=>{}}}])expect(await run({execute,workers},extra),JSON.stringify(Object.keys(extra))).toMatchObject({kind:"done",status:1});
  expect(waits).toEqual([[true,undefined],[true,undefined],[true,undefined]]);expect(world.records().length).toBe(1);expect(world.said).toEqual([]);
 });
},60000);
