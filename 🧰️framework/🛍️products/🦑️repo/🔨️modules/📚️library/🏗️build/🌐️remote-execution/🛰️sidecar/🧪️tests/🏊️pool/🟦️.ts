/** 🏊️ Contract: the pool puller restarts for new code within the pool numbers of the schema (90 s of quiet, at most 10 min of deferral, one handover per 10 min), never for an edit outside its closure, and never waits for an owner in flight: its children are detached and finish it. */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {createSidecarRestartV1,sidecarRestartPolicyV1} from "../../🟦️.ts";
import {superviseGraphChildV1} from "../../👷️agent/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,name:string,text:string)=>{const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);return path;};
const pool={...sidecarRestartPolicyV1,...sidecarRestartPolicyV1.pool};
const rig=(work?:{busy:boolean;restartPending:boolean;wake?:()=>void})=>{
 const root=mkdtempSync(join(tmpdir(),"sidecar-pool-"));scratch.push(root);
 write(root,"main.ts",'import {a} from "./a.ts";\nexport const run=a;\n');const inside=write(root,"a.ts","export const a=1;\n"),outside=write(root,"outside.ts","export const b=1;\n");
 let clock=1_000_000;const events:string[]=[];
 const restart=createSidecarRestartV1({role:"pool",watch:createSidecarClosureWatchV1([join(root,"main.ts")],[],root),...work===undefined?{}:{work},policy:pool,begin:()=>events.push(`begin@${clock}`),drain:()=>events.push("drain"),abort:()=>events.push("abort"),write:()=>{},now:()=>clock,after:()=>{}});
 return{inside,outside,events,advance:(ms:number)=>{clock+=ms;restart.tick();},at:()=>clock};
};

test("the pool numbers are the declared ones: a 5 s look, 90 s quiet, 10 min at most, one handover per 10 min",()=>{
 expect(pool.watchMilliseconds).toBe(5000);expect(pool.quietMilliseconds).toBe(90000);expect(pool.maximumDeferralMilliseconds).toBe(600000);expect(pool.minimumIntervalMilliseconds).toBe(600000);
});

test("a closure that is edited without a pause restarts within the maximum deferral, an edit elsewhere never",()=>{
 const world=rig();appendFileSync(world.outside,"// elsewhere\n");
 const began=world.at();
 for(let step=0;step<200&&world.events.length===0;step++){appendFileSync(world.inside,`// ${step}\n`);world.advance(pool.watchMilliseconds);}
 expect(world.events[0]).toMatch(/^begin@/);
 expect(Number(world.events[0]!.slice(6))-began).toBeLessThanOrEqual(Math.max(pool.maximumDeferralMilliseconds,pool.minimumIntervalMilliseconds)+pool.watchMilliseconds);
});

test("an owner in flight is never waited for: the supervisor restarts when the quiet period is over and the children finish the owner on their own",()=>{
 const work={busy:true,restartPending:false} as {busy:boolean;restartPending:boolean;wake?:()=>void},world=rig(work);
 appendFileSync(world.inside,"// edit\n");
 for(let step=0;step<130&&world.events.length===0;step++)world.advance(pool.watchMilliseconds);
 expect(work.restartPending).toBe(false);expect(world.events[0]).toMatch(/^begin@/);
});

test("stopping the supervisor never leaves the pool child behind: a child that ignores SIGTERM is killed after the grace and stop waits for it",async()=>{
 const root=mkdtempSync(join(tmpdir(),"sidecar-pool-orphan-"));scratch.push(root);
 const pidFile=join(root,"pid"),entry=write(root,"entry.ts",`import {writeFileSync} from "node:fs";\nprocess.on("SIGTERM",()=>{});\nwriteFileSync(${JSON.stringify(pidFile)},String(process.pid));\nsetInterval(()=>{},1000);\n`);
 const controller=new AbortController(),lines:string[]=[];
 const supervisor=superviseGraphChildV1({root,environment:{},signal:controller.signal,write:line=>lines.push(line)},entry,"pool",{graceMilliseconds:400});
 for(let wait=0;wait<100&&!existsSync(pidFile);wait++)await Bun.sleep(50);
 const pid=Number(readFileSync(pidFile,"utf8"));expect(pid).toBeGreaterThan(0);
 const alive=()=>{try{process.kill(pid,0);return true;}catch{return false;}};
 expect(alive()).toBe(true);
 const began=Date.now();controller.abort();await supervisor.stop();
 expect(alive()).toBe(false);expect(Date.now()-began).toBeLessThan(5000);
});

test("the pool reads the host gate in its own words: the grants book the cores, their untouched reservations are kept free, a waiter shows that the machine's own work queues, and the pool's children are no grants",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts");
 const {ownerPoolTargetV1}=await import("../../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts");
 const host={version:1,atMs:1,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:1,openFilesMaximum:100,attachedImages:null};
 const grant=(id:string,cpu:number,reserved:number,observed:number,lent?:number)=>({id,operation:"exec",jobs:cpu,cpu,reservedMegabytes:reserved,admittedAtMs:1,observedMegabytes:observed,pid:1,bootAtMs:0,...lent===undefined?{}:{lentSinceMs:lent}});
 const view={host,grants:[grant("a",2,1536,100),grant("b",1,1536,1536),grant("lent",4,9999,0,5)],waiters:[{request:{id:"w",operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:1,pid:2}]} as never;
 const mapped=ownerPoolHostOfV1(view,31);
 expect(mapped.foreground,"the waiter asks for 1 MB at least: the pool sees what the machine own work queues for").toEqual({cpu:3,unrealizedMegabytes:1436,waiting:[{megabytes:1,waitedMilliseconds:30}]});expect(mapped.cores).toBe(8);expect(mapped.load).toBe(2);
 const target=ownerPoolTargetV1({host:mapped,children:0,childMegabytes:800});
 expect(target.children).toBe(3);expect(target.reason).toBe("yielding");
});

test("the pool tells how long each request of the machine's own work has waited, never counting a farm worker or a lent request, and the pool yields to it after the declared time and never comes back by time",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts");
 const {ownerPoolTargetV1,OWNER_POOL_POLICY_V1:P}=await import("../../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts");
 const host={version:1,atMs:1,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:1,openFilesMaximum:100,attachedImages:null};
 const waiter=(id:string,arrivedAtMs:number,extra:Record<string,unknown>={})=>({request:{id,operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1,perJobMegabytes:0,cpuPerJob:1,...extra},arrivedAtMs,pid:2});
 const view=(waiters:unknown[])=>({host,grants:[],waiters}) as never;
 const waited=(waiters:unknown[])=>ownerPoolHostOfV1(view(waiters),100_000).foreground.waiting.map(row=>row.waitedMilliseconds);
 expect(waited([])).toEqual([]);
 expect(waited([waiter("a",90_000),waiter("b",60_000)])).toEqual([40_000,10_000]);
 expect(waited([waiter("farm",1,{label:"graph-farm"}),waiter("lent",1,{priority:"lent"}),waiter("a",95_000)])).toEqual([0,5000,0]);
 const children=(waited:number)=>ownerPoolTargetV1({host:ownerPoolHostOfV1(view([waiter("plan",100_000-waited,{operation:"graph-plan",label:"graph-plan"})]),100_000),children:6,childMegabytes:800});
 expect(children(4999).children).toBeGreaterThan(0);expect(children(5000)).toEqual({children:0,reason:"waiting"});
 for(const waited of[599_999,600_000,6*3_600_000,48*3_600_000])expect(children(waited)).toEqual({children:0,reason:"waiting"});
});

test("a farmed owner that holds a reservation nobody measures does not keep the pool from starting children: its untouched memory counts at the declared share, the machine's own work in full",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts");
 const {ownerPoolTargetV1}=await import("../../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts");
 const host={version:1,atMs:1,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:3,openFiles:1,openFilesMaximum:100,attachedImages:null};
 const grant=(id:string,reserved:number,observed:number,label?:string)=>({id,operation:"exec",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:1,observedMegabytes:observed,pid:1,bootAtMs:0,...label===undefined?{}:{label}});
 const farm=Array.from({length:6},(_,index)=>grant("f"+index,1536,0,"graph-farm"));
 const mapped=ownerPoolHostOfV1({host,grants:[...farm,grant("own",8000,5000)],waiters:[]} as never,1);
 expect(mapped.foreground.unrealizedMegabytes).toBe(3000+Math.floor(6*1536*0.25));
 expect(ownerPoolHostOfV1({host,grants:farm,waiters:[]} as never,1).foreground.unrealizedMegabytes).toBe(2304);
 const target=ownerPoolTargetV1({host:ownerPoolHostOfV1({host,grants:farm,waiters:[]} as never,1),children:1,childMegabytes:1200});
 expect(target.children).toBeGreaterThanOrEqual(3);
});

test("the pool lists the waiting requests in the gate's service order with the least memory of each: top and install first, then interactive and aged batch, then batch by arrival",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts");
 const host={version:1,atMs:1,platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:1,openFilesMaximum:100,attachedImages:null};
 const waiter=(id:string,megabytes:number,arrivedAtMs:number,extra:Record<string,unknown>={})=>({request:{id,operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:2,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,...extra},arrivedAtMs,pid:2});
 const waiters=[waiter("young",100,999_000),waiter("old",200,998_000),waiter("aged",300,1),waiter("asking",400,999_500,{priority:"interactive"}),waiter("install",500,999_900,{install:true}),waiter("marked",9000,999_800,{priority:"top",minimumMegabytes:600})];
 const rows=ownerPoolHostOfV1({host,grants:[],waiters} as never,1_000_000).foreground.waiting;
 expect(rows.map(row=>[row.megabytes,row.top===true])).toEqual([[600,true],[500,true],[300,false],[400,false],[200,false],[100,false]]);
});

const calm={version:1,atMs:1,platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:5543,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:2,openFiles:1,openFilesMaximum:100,attachedImages:null},HOUR=3_600_000;
const booking=(id:string,reserved:number,observed:number|null,ageMs:number,over:object={})=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:HOUR-ageMs,observedMegabytes:observed,pid:1,bootAtMs:0,...over});

test("a booking whose use nobody measured is kept free for ten minutes only, then its process is missing in the available memory already",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts"),{Database}=await import("bun:sqlite"),oracle=new Database(":memory:");
 try{for(const observed of[null,0,700])for(const age of[0,599_999,600_000,2_100_000]){
  const mapped=ownerPoolHostOfV1({host:calm,grants:[booking("a",2048,observed,age)],waiters:[]} as never,HOUR);
  const expected=oracle.query("SELECT CASE WHEN ?1 IS NULL AND ?2>=600000 THEN 0 ELSE 2048-coalesce(?1,0) END AS open").get(observed,age) as {open:number};
  expect(mapped.foreground.unrealizedMegabytes,`${observed} ${age}`).toBe(expected.open);expect(mapped.foreground.cpu).toBe(1);
 }}finally{oracle.close();}
});

test("only a graph read of the machine itself is fed by the children: beside a cargo run that retains its reservation they give way to a waiting request and none starts",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts"),{ownerPoolSizingV1}=await import("../../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts");
 const waiter={request:{id:"w",operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:1280,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:HOUR-60_000,pid:2};
 const at=(grant:object,available:number,children:number)=>{const host=ownerPoolHostOfV1({host:{...calm,availableMegabytes:available},grants:[grant],waiters:[waiter]} as never,HOUR);return[host.foreground.retainedUnrealizedMegabytes,host.foreground.feedsRead===true,ownerPoolSizingV1({host,children,childMegabytes:681})] as const;};
 const cargo=booking("cargo",1024,0,1_800_000,{operation:"cargo-orchestration",retainReservation:true}),read=booking("read",1024,0,1_800_000,{operation:"graph-plan"});
 expect(at(cargo,4190,0)).toMatchObject([1024,false,{children:0,starts:false}]);
 expect(at(cargo,4190,1)).toMatchObject([1024,false,{children:0,reason:"waiting"}]);
 expect(at(read,4190,0)).toMatchObject([1024,true,{children:1}]);
 expect(at(read,4190,1)[2].reason,"only the room the request can use is kept free, the wait itself stops nobody who feeds the read").not.toBe("waiting");
 expect(at({...read,observedMegabytes:1024},4190,0)[1],"a read that has filled its reservation needs no feeding").toBe(false);
});

test("a calm machine with an old unmeasured booking takes part, and a waiting request or critical pressure still ends its children at once",async()=>{
 const {ownerPoolHostOfV1}=await import("../../🏊️pool/🟦️.ts"),{ownerPoolSizingV1}=await import("../../../../🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🟦️.ts");
 const grants=[booking("build",2478,null,2_100_000),booking("service",739,611,HOUR)],sized=(host:object,waiters:object[]=[],children=0)=>ownerPoolSizingV1({host:ownerPoolHostOfV1({host:{...calm,...host},grants,waiters} as never,HOUR),children,childMegabytes:1100});
 expect(sized({}).children).toBeGreaterThanOrEqual(1);
 expect(ownerPoolSizingV1({host:ownerPoolHostOfV1({host:calm,grants:[booking("build",2478,null,60_000),grants[1]],waiters:[]} as never,HOUR),children:0,childMegabytes:1100}).children,"a young one keeps its room").toBe(0);
 const waiter={request:{id:"w",operation:"command",priority:"interactive",minimumJobs:1,preferredJobs:1,fixedMegabytes:3600,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:HOUR-60_000,pid:2};
 expect(sized({},[waiter],2)).toMatchObject({children:0,reason:"waiting"});
 expect(sized({pressure:"critical"},[],2)).toMatchObject({children:0,reason:"pressure"});
});

test("a machine whose disk is short runs no child, an unreadable volume changes nothing",async()=>{
 const {ownerPoolDiskAllowsV1,ownerPoolTargetV1}=await import("../../🏊️pool/🟦️.ts");
 expect([3.6,9.99,10,64].map(gib=>ownerPoolDiskAllowsV1("/",()=>Math.round(gib*2**30)))).toEqual([false,false,true,true]);
 expect(ownerPoolDiskAllowsV1("/",()=>{throw Error("gone");})).toBe(true);
 expect(ownerPoolTargetV1(()=>({children:3,reason:null}),true)).toEqual({children:0,reason:"yielding"});
});
