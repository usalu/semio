/** 🧮️ Contract: a graph plan books the memory of its slice worker in the machine-wide gate before the worker starts and holds it until it is released, so a build that does not fit beside it queues behind it in the fair queue, starts when the plan ends, and a plan that waits can be cancelled without leaving a waiter behind. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {Database} from "bun:sqlite";
import {spawn,spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityWaitV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/📌️policy/🟦️.ts";
import {graphPlanObserverV1,reserveGraphPlanCapacityV1} from "../../🟦️.ts";
import {createSlicePoolV1} from "../../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import inherited from "./🧫️fixtures/🔣️inherited-requester.json" with {type:"json"};
import {ownedRequesterEnvironmentV1,requesterOfV1,alive} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import custody from "./🧫️fixtures/🔣️custody.json" with {type:"json"};
import retainedGrant from "./🧫️fixtures/🔣️retained-grant.json" with {type:"json"};
import oneGrant from "./🧫️fixtures/🔣️one-grant.json" with {type:"json"};
import retry from "../../../🏡️resident/🧪️tests/🪫️reservation-shrink/📈️retry.json" with {type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"plan-capacity-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null,...over});
const fast=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const sample=async()=>({host:host(),swappedOutMegabytes:0});
const grants=(directory:string)=>existsSync(join(directory,"grants"))?readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")):[];
const queue=(directory:string)=>existsSync(join(directory,"queue"))?readdirSync(join(directory,"queue")):[];
const until=async(test:()=>boolean,milliseconds=3000)=>{const started=Date.now();while(!test()&&Date.now()-started<milliseconds)await new Promise(done=>setTimeout(done,10));return test();};
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const build=(directory:string,megabytes:number,body:()=>Promise<void>)=>withHostCapacityV1({directory,policy:fast,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1},control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample},body);

test("with the gate off a plan reserves nothing and is never refused",async()=>{
 const directory=fresh(),reservation=await reserveGraphPlanCapacityV1({megabytes:6000,environment:{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY:"off"},directory,policy:fast,write:()=>undefined});
 reservation.attach(process.pid);reservation.release();reservation.release();expect(grants(directory)).toEqual([]);
},60000);

test("a plan books its megabytes, a build that does not fit beside it queues behind it and starts when the plan is released, and the booking records the worker it observes",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},order:string[]=[];
 const reservation=await reserveGraphPlanCapacityV1({megabytes:20000,environment,directory,policy:fast,write:()=>undefined,sample});
 expect(grants(directory).length).toBe(1);
 const grant=JSON.parse(readFileSync(join(directory,"grants",grants(directory)[0]!),"utf8"));
 expect(grant.label).toBe("graph-plan");expect(grant.reservedMegabytes).toBe(20000);
 reservation.attach(process.pid);
 const queued=build(directory,20000,async()=>{order.push("build");});
 expect(await until(()=>queue(directory).length===1)).toBe(true);await new Promise(done=>setTimeout(done,200));expect(order).toEqual([]);
 order.push("release");reservation.release();await queued;
 expect(order).toEqual(["release","build"]);expect(await until(()=>grants(directory).length===0)).toBe(true);
},60000);

test("a build that fits beside the plan runs at once",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"},reservation=await reserveGraphPlanCapacityV1({megabytes:6000,environment,directory,policy:fast,write:()=>undefined,sample});
 let ran=false;await build(directory,6000,async()=>{ran=true;expect(grants(directory).length).toBe(2);});expect(ran).toBe(true);reservation.release();
 expect(await until(()=>grants(directory).length===0)).toBe(true);
},60000);

test("an independently launched process cannot borrow an active graph reservation after the forecast ramp",async()=>{
 const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},fixture=retainedGrant;
 const policy=readHostCapacityPolicyV1({...fast,wait:{...fast.wait,heartbeatMilliseconds:50},memory:{...fast.memory,rampMilliseconds:fixture.forecastRampMilliseconds,rampIdleAfterMilliseconds:fixture.forecastRampMilliseconds,settledAfterMilliseconds:fixture.forecastRampMilliseconds}});
 const reservation=await reserveGraphPlanCapacityV1({megabytes:fixture.planMegabytes,minimumMegabytes:fixture.planMegabytes,environment,directory,policy,observe:async()=>fixture.planObservedMegabytes,write:()=>undefined,
  sample:async()=>({host:host({totalMegabytes:fixture.hostMegabytes,availableMegabytes:fixture.initialAvailableMegabytes}),swappedOutMegabytes:0}),
 });
 const ledger=()=>JSON.parse(readFileSync(join(directory,"grants",grants(directory)[0]!),"utf8"));
 const waitPath=join(directory,"contender-wait.json"),bodyPath=join(directory,"contender-body.json"),pidPath=join(directory,"contender-pid.json");
 const child= `
import {renameSync,writeFileSync} from "node:fs";
import {withHostCapacityV1,newHostCapacityIdV1} from ${JSON.stringify(
  new URL("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts",import.meta.url).href,
 )};
const {directory,environment,policy,fixture,sample,waitPath,bodyPath,pidPath}=JSON.parse(process.argv[1]);
writeFileSync(pidPath,String(process.pid));
const signal=AbortSignal.timeout(6000);
const control={signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
let reported=false;
await withHostCapacityV1({directory,environment,policy,control,request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.contenderMegabytes,minimumMegabytes:fixture.contenderMegabytes,perJobMegabytes:0,cpuPerJob:1},
 sample:async()=>({host:{...sample,atMs:Date.now()},swappedOutMegabytes:0}),write:()=>undefined,onWait:row=>{
  if(reported)return;
  const pending=waitPath+".tmp";writeFileSync(pending,JSON.stringify(row));renameSync(pending,waitPath);reported=true;
 },
},async grant=>writeFileSync(bodyPath,JSON.stringify({pid:process.pid,megabytes:grant.reservedMegabytes})));
`;
 const db=new Database(":memory:");
 let worker:ReturnType<typeof Bun.spawn>|undefined;const contenderPid=()=>existsSync(pidPath)?Number(readFileSync(pidPath,"utf8")):undefined;
 try{
  worker=Bun.spawn([process.execPath,"-e","setInterval(()=>undefined,1000)"],{stdout:"ignore",stderr:"ignore"});
  reservation.attach(worker.pid);
  expect(await until(()=>ledger().observedMegabytes===fixture.planObservedMegabytes&&Date.now()-ledger().admittedAtMs>=fixture.contenderDelayMilliseconds)).toBe(true);
  const launcher='require("node:child_process").spawn(process.execPath,["-e",process.argv[1],process.argv[2]],{detached:true,stdio:"ignore"}).unref()';
  expect(await Bun.spawn([process.execPath,"-e",launcher,child,JSON.stringify({directory,environment,policy,fixture,waitPath,bodyPath,pidPath,
   sample:host({totalMegabytes:fixture.hostMegabytes,availableMegabytes:fixture.laterAvailableMegabytes}),
  })],{stdout:"ignore",stderr:"ignore"}).exited,"the contender is launched by a process that ends at once, so it is not a descendant of the grant holder").toBe(0);
  const expected=db.query("select ?1 - ?2 >= ?3 as alone, ?1 - ?2 - max(0, ?4 - ?5) >= ?3 as together").get(
   fixture.laterAvailableMegabytes,fixture.desktopFloorMegabytes,fixture.contenderMegabytes,fixture.planMegabytes,fixture.planObservedMegabytes,
  );
  expect(expected).toEqual({alone:1,together:0});
  expect(await until(()=>existsSync(waitPath)||existsSync(bodyPath))).toBe(true);
  expect(existsSync(bodyPath)).toBe(false);
  expect(JSON.parse(readFileSync(waitPath,"utf8"))).toMatchObject({reason:"memory",floorMegabytes:fixture.desktopFloorMegabytes,active:1});
  expect(ledger()).toMatchObject({operation:"graph-plan",retainReservation:true,reservedMegabytes:fixture.planMegabytes});
  worker.kill();expect(await worker.exited).not.toBe(0);
  reservation.release();
  expect(await until(()=>existsSync(bodyPath),10000)).toBe(true);
  expect(JSON.parse(readFileSync(bodyPath,"utf8"))).toEqual({pid:contenderPid(),megabytes:fixture.contenderMegabytes});
  expect(await until(()=>grants(directory).length===0&&queue(directory).length===0)).toBe(true);
 }finally{
  if(contenderPid()!==undefined)try{process.kill(contenderPid()!,"SIGKILL");}catch{}
  if(worker!==undefined){worker.kill();await worker.exited;}
  reservation.release();
  db.close();
 }
},15000);

test("a plan that waits for memory is cancelled by its signal, rejects with the reason and leaves no waiter behind",async()=>{
 const directory=fresh(),controller=new AbortController(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8"};
 const waiting=reserveGraphPlanCapacityV1({megabytes:6000,environment,directory,policy:fast,write:()=>undefined,signal:controller.signal,sample:async()=>({host:host({availableMegabytes:300,pressure:"critical"}),swappedOutMegabytes:0})}).then(()=>undefined,error=>error);
 expect(await until(()=>queue(directory).length===1)).toBe(true);controller.abort(new Error("plan cancelled"));
 expect((await waiting).message).toBe("plan cancelled");expect(queue(directory)).toEqual([]);expect(grants(directory)).toEqual([]);
},60000);


const deferred=<T>()=>{let resolve!:(value:T)=>void;const promise=new Promise<T>(done=>{resolve=done;});return {promise,resolve};};
const inertReaper={reap:async()=>0,killNow:()=>undefined};

test("a running cancelled slice keeps a conflicting native booking waiting until worker cleanup",async()=>{
 const directory=fresh(),controller=new AbortController(),started=deferred<void>(),terminating=deferred<void>(),reaped=deferred<void>(),db=new Database(":memory:");
 const reason=Error(custody.cancelled),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory};
 const fits=db.query("select ?1 + ?2 <= ?3 as possible").get(custody.planMegabytes,custody.competingMegabytes,custody.hostMegabytes) as {possible:number};
 const pool=createSlicePoolV1({
  workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:custody.hostMegabytes,unlearnedMegabytes:custody.planMegabytes,reaper:inertReaper,
  wardenHold:()=>undefined,
  reserve:({megabytes,minimumMegabytes,signal}:Parameters<typeof reserveGraphPlanCapacityV1>[0])=>reserveGraphPlanCapacityV1({megabytes,minimumMegabytes,signal,environment,directory,policy:fast,write:()=>undefined,sample}),
  createWorker:()=>{queueMicrotask(()=>started.resolve());return{pid:process.pid,on:()=>undefined,terminate:async()=>{terminating.resolve();await reaped.promise;return 0;}};},
 });
 let competitor:Promise<void>|undefined,admitted=false;
 const run=pool.run({root:directory},{signal:controller.signal}).catch(error=>error);
 try{
  await started.promise;
  expect(grants(directory)).toHaveLength(1);
  competitor=build(directory,custody.competingMegabytes,async()=>{admitted=true;});
  expect(await until(()=>queue(directory).length===1)).toBe(true);
  controller.abort(reason);
  await terminating.promise;
  expect(await until(()=>admitted,custody.observeWhileReapingMilliseconds)).toBe(Boolean(fits.possible));
  expect(grants(directory)).toHaveLength(1);
  reaped.resolve();
  expect(await run).toBe(reason);
  await competitor;
  expect(admitted).toBe(true);
 }finally{
  controller.abort(reason);reaped.resolve();
  await run;await competitor;await pool.close();db.close();
 }
},60000);

test("cancellation during limiter creation releases both allocations before any worker starts",async()=>{
 const opened=deferred<void>(),limitReady=deferred<void>(),controller=new AbortController(),reason=Error(custody.cancelled);
 let starts=0,releases=0,limitReleases=0;
 const pool=createSlicePoolV1({
  workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:custody.hostMegabytes,unlearnedMegabytes:custody.planMegabytes,reaper:inertReaper,
  headroom:()=>({limitBytes:custody.hostMegabytes*1048576,currentBytes:0}),
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>{releases++;}}),
  limiter:{create:async()=>{opened.resolve();await limitReady.promise;return{attach:async()=>undefined,onBreach:()=>undefined,release:async()=>{limitReleases++;}};}},
  createWorker:()=>{starts++;return{pid:process.pid,on:(event:string,fn:(value:unknown)=>void)=>{if(event==="message")queueMicrotask(()=>fn({type:"done",graph:{}}));},terminate:async()=>0};},
 });
 const run=pool.run({root:"/tmp/plan-start-cancel"},{signal:controller.signal}).catch(error=>error);
 try{
  await opened.promise;
  controller.abort(reason);limitReady.resolve();
  expect(await run).toBe(reason);
  await pool.close();
  expect({starts,releases,limitReleases}).toEqual({starts:0,releases:1,limitReleases:1});
 }finally{controller.abort(reason);limitReady.resolve();await run;await pool.close();}
},60000);

test("a synchronous slice worker startup failure releases the untransferred allocations",async()=>{
 const reason=Error(custody.spawnFailure);
 let releases=0,limitReleases=0;
 const pool=createSlicePoolV1({
  workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:custody.hostMegabytes,unlearnedMegabytes:custody.planMegabytes,reaper:inertReaper,
  headroom:()=>({limitBytes:custody.hostMegabytes*1048576,currentBytes:0}),
  reserve:async({megabytes}:{megabytes:number})=>({megabytes,attach:()=>undefined,release:()=>{releases++;}}),
  limiter:{create:async()=>({attach:async()=>undefined,onBreach:()=>undefined,release:async()=>{limitReleases++;}})},
  createWorker:()=>{throw reason;},
 });
 try{
  await expect(pool.run({root:"/tmp/plan-start-error"})).rejects.toBe(reason);
  expect({releases,limitReleases}).toEqual({releases:1,limitReleases:1});
 }finally{await pool.close();}
},60000);

test("the actual graph reservation gate reports fair queue ordering even when a plan fits",async()=>{
 const directory=fresh(),messages:string[]=[],frontViews:HostCapacityWaitV1[]=[],views:HostCapacityWaitV1[]=[],begin=new AbortController(),tail=new AbortController(),environment={LANG:"en_US.UTF-8"};
 const policy=readHostCapacityPolicyV1({...fast,wait:{...fast.wait,bypassMilliseconds:40}});
 const held=await reserveGraphPlanCapacityV1({megabytes:12000,environment,directory,policy,write:()=>undefined,sample});
 const front=reserveGraphPlanCapacityV1({megabytes:20000,environment,directory,policy,write:line=>messages.push(line),sample,signal:begin.signal,onWait:view=>frontViews.push(view)}).then(grant=>{grant.release();},error=>error);
 try{
  expect(await until(()=>frontViews.filter(view=>view.reason==="memory").length>=4)).toBe(true);
  expect(messages.some(line=>line.includes("not enough free memory"))).toBe(true);
  const last=reserveGraphPlanCapacityV1({megabytes:3000,minimumMegabytes:2048,environment,directory,policy,write:()=>undefined,sample,signal:tail.signal,onWait:view=>views.push(view)}).then(grant=>{grant.release();},error=>error);
  try{
   expect(await until(()=>views.length>0)).toBe(true);
   expect(views[0]).toMatchObject({reason:"queue-order",active:1,queued:2,minimumMegabytes:2048});
   expect(views[0]!.spareMegabytes).toBeGreaterThanOrEqual(3000);
  }finally{tail.abort(Error("cancel queued plan"));expect((await last)?.message).toBe("cancel queued plan");}
 }finally{begin.abort(Error("cancel first plan"));await front;held.release();}
 expect(await until(()=>queue(directory).length===0&&grants(directory).length===0)).toBe(true);
},60000);

test("the actual graph reservation gate supplies the measured memory shortage",async()=>{
 const directory=fresh(),controller=new AbortController(),environment={LANG:"en_US.UTF-8"},views:HostCapacityWaitV1[]=[];
 const program=reserveGraphPlanCapacityV1({megabytes:6000,minimumMegabytes:2048,environment,directory,policy:fast,write:()=>undefined,signal:controller.signal,onWait:view=>views.push(view),sample:async()=>({host:host({availableMegabytes:2500}),swappedOutMegabytes:0})}).then(grant=>{grant.release();},error=>error);
 try{
  expect(await until(()=>views.length>0)).toBe(true);
  expect(views[0]).toMatchObject({reason:"memory",active:0,queued:1,minimumMegabytes:2048});
  expect(views[0]!.spareMegabytes).toBeLessThan(2048);
 }finally{controller.abort(Error("cancel memory wait"));expect((await program)?.message).toBe("cancel memory wait");}
 expect(queue(directory)).toEqual([]);
},60000);

const table:readonly (readonly [number,number,number])[]=[[process.pid,1,300],[7001,process.pid,4000],[7002,7001,1000],[7003,7002,700],[7004,1,900]];
const oracle=(root:number)=>{const database=new Database(":memory:");database.run("create table process(pid integer primary key,parent integer,megabytes integer)");for(const row of table)database.run("insert into process values (?,?,?)",[...row]);
 const total=database.query("with recursive tree(pid) as (select ? union select process.pid from process join tree on process.parent=tree.pid) select coalesce(sum(megabytes),0) as total from process where pid in (select pid from tree)").get(root) as {total:number};database.close();return total.total;};
const tree=async(pid:number)=>oracle(pid);

test("the observer of a plan counts the attached worker tree once and nothing for the service that holds the grant",async()=>{
 let worker:number|undefined;const observe=graphPlanObserverV1(()=>worker,tree);
 expect(await observe(process.pid)).toBe(0);worker=7001;
 expect(await observe(7001)).toBe(5700);expect(await observe(process.pid)).toBe(0);expect(oracle(process.pid)).toBe(6000);expect(oracle(7001)).toBe(5700);
});

test("the booking of a plan shows the memory of its worker tree once, not the worker twice (the service is its parent), so no build waits behind a shortage that is not there",async()=>{
 const directory=fresh(),beating=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0,heartbeatMilliseconds:20}});
 const reservation=await reserveGraphPlanCapacityV1({megabytes:8000,environment:{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},directory,policy:beating,write:()=>undefined,sample,observe:tree});
 const read=()=>{const name=grants(directory)[0];return name===undefined?undefined:JSON.parse(readFileSync(join(directory,"grants",name),"utf8")).observedMegabytes as number|undefined;};
 await new Promise(done=>setTimeout(done,200));expect(read()??0).toBe(0);
 reservation.attach(7001);
 expect(await until(()=>(read()??0)>0)).toBe(true);
 for(let beat=0;beat<5;beat++){await new Promise(done=>setTimeout(done,30));expect(read()).toBe(oracle(7001));}
 reservation.release();expect(await until(()=>grants(directory).length===0)).toBe(true);
},60000);

test("on a 16 GB machine the graph is computed with a grant of at least its minimum and at most what it asked, whatever else the host holds, and the minimum is the one the policy derives for the rebuild",async()=>{
 const minimum=buildPolicy.hostCapacity.estimates.rebuildMinimumMegabytes,graph=buildPolicy.hostCapacity.operations.find(row=>row.name==="graph")!;
 expect<number|undefined>(minimum,"the rebuild minimum is the least the graph operation itself runs with").toBe(graph.minimumMegabytes);
 const small=(available:number)=>async()=>({host:host({totalMegabytes:16384,availableMegabytes:available}),swappedOutMegabytes:0});
 for(const available of [2048+minimum!,2048+4000,2048+9000]){
  const directory=fresh(),reservation=await reserveGraphPlanCapacityV1({megabytes:7168,minimumMegabytes:minimum,environment:{LANG:"en_US.UTF-8"},directory,policy:fast,write:()=>undefined,sample:small(available)});
  expect(reservation.megabytes,String(available)).toBe(Math.min(7168,available-2048));
  expect(reservation.megabytes).toBeGreaterThanOrEqual(minimum!);reservation.release();
  expect(await until(()=>grants(directory).length===0)).toBe(true);
 }
 const refused=await reserveGraphPlanCapacityV1({megabytes:7168,minimumMegabytes:minimum,environment:{LANG:"en_US.UTF-8"},directory:fresh(),policy:fast,write:()=>undefined,sample:async()=>({host:host({totalMegabytes:3072,availableMegabytes:3000}),swappedOutMegabytes:0})}).then(()=>"",error=>(error as Error).message);
 expect(refused,"a machine that can never give the minimum is refused at once, naming the numbers").toContain("3072");
},60000);

test("the graph capacity gate accepts a partial fitting retry and queues below its measured floor",async()=>{
 const directory=fresh(),environment={LANG:"en_US.UTF-8"},controller=new AbortController(),waiting=deferred<HostCapacityWaitV1>();
 let spare=retry.minimumMegabytes-1,started=false;
 const pending=reserveGraphPlanCapacityV1({megabytes:retry.initialMegabytes,minimumMegabytes:retry.minimumMegabytes,floorMegabytes:retry.minimumMegabytes,environment,directory,policy:fast,write:()=>undefined,signal:controller.signal,onWait:waiting.resolve,sample:async()=>({host:host({totalMegabytes:16384,availableMegabytes:2048+spare}),swappedOutMegabytes:0})}).then(grant=>{started=true;return grant;});
 try{
  expect(await Promise.race([waiting.promise,pending.then(()=>null)])).toMatchObject({minimumMegabytes:retry.minimumMegabytes});
  expect(started).toBe(false);
  spare=retry.fittingMegabytes;
  const grant=await pending;
  expect(grant.megabytes).toBe(retry.fittingMegabytes);
 }finally{
  controller.abort();
  await pending.then(grant=>grant.release(),()=>undefined);
  expect(await until(()=>grants(directory).length===0)).toBe(true);
 }
},15000);

test("a plan that outgrows its grant again and again books every growth into the one grant of its process: one grant row, the reservation is the sum, and release frees all of it",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},fixture=oneGrant,rows=()=>grants(directory).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")) as {operation:string;reservedMegabytes:number});
 const reservation=await reserveGraphPlanCapacityV1({megabytes:fixture.planMegabytes,environment,directory,policy:fast,write:()=>undefined,sample});
 reservation.attach(process.pid);
 let added=0;for(const growth of fixture.growths)added+=await reservation.grow({megabytes:growth.extraMegabytes});
 expect(added).toBe(fixture.growths.reduce((sum,growth)=>sum+growth.extraMegabytes,0));
 expect(rows().filter(row=>row.operation==="graph-plan")).toHaveLength(fixture.expectedGrants);
 expect(rows()[0]!.reservedMegabytes).toBe(fixture.expectedReservedMegabytes);
 let ran=false;const contender=build(directory,fixture.competingMegabytes,async()=>{ran=true;});
 expect(await until(()=>queue(directory).length===1)).toBe(true);expect(ran).toBe(false);
 reservation.release();await contender;expect(ran).toBe(true);expect(await until(()=>grants(directory).length===0)).toBe(true);
 expect(await reservation.grow({megabytes:100}),"a released grant grows by nothing").toBe(0);
},15000);

test("a growth that waits for memory ends with its signal and leaves neither a waiter nor a second grant behind",async()=>{
 const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},fixture=oneGrant;
 const reservation=await reserveGraphPlanCapacityV1({megabytes:fixture.planMegabytes,environment,directory,policy:fast,write:()=>undefined,sample});
 let open=()=>{};const held=new Promise<void>(done=>{open=done;}),blocker=build(directory,fixture.blockingMegabytes,()=>held);
 expect(await until(()=>grants(directory).length===2)).toBe(true);
 const controller=new AbortController(),reason=Error("growth cancelled"),waiting=reservation.grow({megabytes:fixture.waitingGrowthMegabytes,signal:controller.signal}).catch(error=>error);
 expect(await until(()=>queue(directory).length===1)).toBe(true);controller.abort(reason);
 expect(await waiting).toBe(reason);expect(await until(()=>queue(directory).length===0)).toBe(true);expect(grants(directory)).toHaveLength(2);
 open();await blocker;reservation.release();expect(await until(()=>grants(directory).length===0)).toBe(true);
},15000);


test("a plan request is owned by the process that makes it, whatever requester the service inherited from the command that spawned it, and is not refused as abandoned while that process lives",async()=>{
 const other=spawn(process.execPath,["--eval","setTimeout(()=>{},60000)"],{stdio:"ignore"});
 try{
  await until(()=>spawnSync("ps",["-o","lstart=","-p",String(other.pid)]).stdout.toString().trim()!=="");
  const dead=spawnSync(process.execPath,["--eval","0"]).pid,started=(pid:number)=>Date.parse(spawnSync("ps",["-o","lstart=","-p",String(pid)],{env:{...process.env,LC_ALL:"C"}}).stdout.toString().trim());
  const values:Record<string,string|undefined>={absent:undefined,malformed:"not-a-requester",dead:`${dead}:${Date.now()-60000}`,other:`${other.pid}:${started(other.pid!)}`};
  for(const row of inherited.cases){
   const directory=fresh(),environment:NodeJS.ProcessEnv={LANG:"en_US.UTF-8",...values[row.inherited]===undefined?{}:{[inherited.variable]:values[row.inherited]}};
   const owned=requesterOfV1(ownedRequesterEnvironmentV1(environment));
   expect(owned?.pid,row.name).toBe(process.pid);
   expect(Math.abs((owned?.startMs??0)-(Date.now()-process.uptime()*1000)),row.name).toBeLessThan(5000);
   expect(alive(owned!.pid,owned!.startMs),row.name).toBe(inherited.expected.stillAlive);
   const reservation=await reserveGraphPlanCapacityV1({megabytes:6000,environment,directory,policy:fast,write:()=>undefined,sample});
   expect(grants(directory).length,row.name).toBe(1);reservation.release();
   expect(await until(()=>grants(directory).length===0)).toBe(true);
  }
 }finally{other.kill("SIGKILL");}
},60000);
