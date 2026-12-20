/** 🧷️ Contract: the capacity grant of a slice load is booked from the need measured on the worker, never from the memory sampled free at one second: no booking lies below the measured peak with headroom (while the host can give it), a worker over its grant is held stopped for the growth it waits for instead of being ended and cut, a cut caused by a shrunk grant says so in its own message (English and German) and names the grant, and the plan-limit message keeps naming the plan limit.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {GRAPH_CUT_POLICY_V1} from "../../../🧠️memory/✂️cut/🟨️.mjs";
import {farmReservationsV1} from "../../../🧠️memory/🪜️plan-stage/🟨️.mjs";
import {reserveWalkFarmV1} from "../../../🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🟨️.mjs";
import coldAdmission from "./cold-admission.json";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {sliceBookingV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import fixture from "./📋️cases.json" with {type:"json"};

delete process.env.SEMIO_HOST_CAPACITY;
const MiB=1048576,wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number;measuredBookingBasisPoints:number},guard=HOST_POLICY_V1.slicePlanGuard,growth=HOST_POLICY_V1.sliceGrantGrowth as Record<string,number>;
type Ask={signal?:AbortSignal;megabytes:number;minimumMegabytes?:number;nestedWaitMilliseconds?:number;parentGrant?:string};
type Fake={emit:(event:string,...values:unknown[])=>void;env:Record<string,string|undefined>;calls:string[]};
const reaper={reap:async()=>0,killNow:()=>undefined};

test("the booking equals an independent Python oracle on every language-agnostic case and never lies below the measured peak with headroom",()=>{
 expect(fixture.policy).toEqual({hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:elasticity.maximumMegabytes,minimumMegabytes:elasticity.minimumMegabytes,unlearnedMegabytes:HOST_POLICY_V1.sliceUnlearnedMegabytes,measuredBasisPoints:elasticity.measuredBookingBasisPoints});
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {bookings:unknown[];replay:number[];nestedReadmission:{minimumMegabytes:number;waitMilliseconds:number};externalCanRetry:boolean},expected=oracle.bookings;
 expect(oracle.nestedReadmission).toEqual({minimumMegabytes:fixture.nestedReadmission.minimumMegabytes,waitMilliseconds:fixture.nestedReadmission.waitMilliseconds});
 expect(oracle.replay).toEqual(fixture.replay.minimumBookings);expect(oracle.externalCanRetry).toBe(true);
 fixture.bookings.forEach((row,index)=>{
  const got=sliceBookingV1({...row.input,maximumMegabytes:fixture.policy.maximumMegabytes,hostCapBasisPoints:fixture.policy.hostCapBasisPoints,minimumMegabytes:fixture.policy.minimumMegabytes,unlearnedMegabytes:fixture.policy.unlearnedMegabytes,measuredBasisPoints:fixture.policy.measuredBasisPoints});
  expect(got,row.id).toEqual({wantedMegabytes:row.wantedMegabytes,minimumMegabytes:row.minimumMegabytes});expect<unknown>(got,row.id+" (oracle)").toEqual(expected[index]);
 });
 const grants=fixture.grants;
 for(const grant of grants.grantSeries.filter(value=>value<grants.minimumBooking))expect(grant,"every logged shrunk grant lies below the measured need").toBeLessThan(Math.ceil(grants.workerPeakMegabytes*fixture.policy.measuredBasisPoints/10000));
});

const harness=(options:{footprint:number;grant:number;partial:number;growthMaximum:number;externalRetry?:number}) => {
 const workers:Fake[]=[],asks:Ask[]=[];let grows=0,observations=0;
 const pool=createSlicePoolV1({reaper,workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},growth:{...growth,maximum:options.growthMaximum,...options.externalRetry===undefined?{}:{cutsBeforeReadmit:1}},wardenHold:()=>undefined,hostPressure:()=>options.externalRetry===undefined?"normal":"warn",report:()=>undefined,claims:{claim:()=>undefined,release:()=>undefined},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{asks.push(ask);return{megabytes:asks.length===1?options.grant:options.externalRetry??Math.max(options.grant,ask.minimumMegabytes??0),attach:()=>undefined,grow:async(more:Ask)=>{asks.push(more);grows++;await wait(60);return grows===1?options.partial:more.megabytes;},release:()=>undefined};},
  observe:async()=>{observations++;return options.footprint;},
  createWorker:(_url:unknown,_data:unknown,env:Record<string,string|undefined>)=>{const listeners:Record<string,(...values:unknown[])=>void>={},calls:string[]=[],fake:Fake={emit:(event,...values)=>listeners[event]?.(...values),env,calls};workers.push(fake);
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},suspend:()=>{calls.push("suspend");},resume:()=>{calls.push("resume");},terminate:async()=>{calls.push("terminate");return 0;}};}});
 return{pool,workers,asks,observations:()=>observations};
};

test("an external kill within the worker grant retries the smaller graph at its normal floor",async()=>{
 const row=fixture.externalKill;
 expect(Math.ceil(row.usedMegabytes*row.headroomBasisPoints/10000)).toBeGreaterThan(row.retryMegabytes);
 const {pool,workers,asks,observations}=harness({footprint:row.usedMegabytes,grant:row.reservedMegabytes,externalRetry:row.retryMegabytes,partial:0,growthMaximum:0});
 const run=pool.run({root:"/tmp/grant-floor-external-kill"},{}).then(value=>value,error=>error);
 try{
  for(let tries=0;observations()===0&&tries<300;tries++)await wait(10);
  expect(observations()).toBeGreaterThan(0);
  await Promise.resolve();
  workers[0]!.emit("exit",null,"SIGKILL");
  for(let tries=0;asks.length<2&&tries<300;tries++)await wait(10);
  expect(asks[1]?.minimumMegabytes).toBeLessThanOrEqual(row.retryMegabytes);
  for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
  workers[1]!.emit("message",{type:"done",graph:{ok:true}});
  expect(await run).toEqual({graph:{ok:true}});
 }finally{await pool.close();}
},10000);

test("a worker measured at 4490 MB over a 2048 MB grant whose first growth gave only a little is held stopped for the next growth: it is not ended, not cut, and runs on the same process",async()=>{
 const{pool,workers,asks}=harness({footprint:4490,grant:2048,partial:256,growthMaximum:1}),run=pool.run({root:"/tmp/grant-floor-wait"},{});
 for(let tries=0;workers.length<1&&tries<300;tries++)await wait(10);
 const first=workers[0]!;for(let tries=0;first.calls.filter(call=>call==="resume").length<2&&tries<300;tries++)await wait(10);
 expect(first.calls.slice(0,4)).toEqual(["suspend","resume","suspend","resume"]);expect(first.calls).not.toContain("terminate");
 expect(asks.length).toBeGreaterThanOrEqual(3);expect(pool.stats().overGrant).toBe(0);expect(workers).toHaveLength(1);
 first.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
},20000);

test("a growth the broker refused for good (growth disabled) still ends the worker and admits it again, never below the measured peak with headroom",async()=>{
 const{pool,workers,asks}=harness({footprint:4490,grant:2048,partial:256,growthMaximum:0}),run=pool.run({root:"/tmp/grant-floor-readmit"},{});
 for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
 workers[1]!.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await pool.close();
 expect(pool.stats().overGrant).toBe(1);
 expect(asks[1]!.minimumMegabytes!).toBeGreaterThanOrEqual(Math.ceil(4490*elasticity.measuredBookingBasisPoints/10000));
});

test("the managed browser graph can wait for the measured nested shortfall through the readmission budget",async()=>{
 const row=fixture.nestedReadmission;
 const {pool,workers,asks}=harness({footprint:row.usedMegabytes,grant:row.reservedMegabytes,partial:0,growthMaximum:0}),run=pool.run({root:"/tmp/managed-cad-grant-readmit",grant:row.parent},{});
 try{
  for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
  workers[1]!.emit("message",{type:"done",graph:{ok:true}});
  expect(await run).toEqual({graph:{ok:true}});
  const retry=asks[1]!;
  expect(retry.parentGrant).toBe(row.parent);
  expect(retry.minimumMegabytes!).toBeGreaterThanOrEqual(row.minimumMegabytes);
  expect(retry.nestedWaitMilliseconds).toBe(row.waitMilliseconds);
 }finally{await pool.close();}
},20000);

test("headroom above the cap does not cut a measured load that fits the cap",async()=>{
 for(const row of fixture.headroomOnly){
  const {pool,workers,asks}=harness({footprint:row.usedMegabytes,grant:row.reservedMegabytes,partial:0,growthMaximum:0}),run=pool.run({root:"/tmp/grant-floor-cap-"+row.usedMegabytes},{});
  try{
   for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
   expect(workers.length).toBeGreaterThanOrEqual(2);
   expect(asks[1]!.minimumMegabytes).toBe(row.minimumMegabytes);
   workers[1]!.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});
  }finally{await pool.close();}
 }
},20000);

test("the cut caused by a grant below the need names the grant, the cut caused by the plan limit names the plan limit, in English and German, with every placeholder",()=>{
 const values={seconds:12,phase:"inference",done:3,total:78,owners:"",used:2,budget:6,kind:"4490",minimum:0,floor:0,limit:1871};
 const grant=renderBothV1("host-slice-owners-cut-grant",values)!,plan=renderBothV1("host-slice-owners-cut",{...values,limit:6553})!;
 for(const language of ["en","de"] as const){for(const number of ["12","2","6","4490","1871"])expect(grant[language]).toContain(number);for(const number of ["12","2","6","4490","6553"])expect(plan[language]).toContain(number);expect(grant[language]).not.toBe(plan[language]);}
 expect(grant.en).toContain("capacity grant");expect(grant.de).toContain("Kapazitätszusage");expect(plan.en).toContain("a plan may take");expect(plan.de).toContain("ein Plan");
 expect(grant.en).not.toContain("a plan may take");
});

test("a load whose grant stays below its need is cut under the grant key, keeps its measured peak across the cuts, runs alone at the last step and finishes: no refusal, no repeated cut line per level",async()=>{
 const decisions:{key:string;used:number;limit?:number}[]=[],workers:Fake[]=[],lines:string[]=[];
 const pool=createSlicePoolV1({reaper,workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},growth:{...growth,maximum:1,cooldownMilliseconds:0},wardenHold:()=>undefined,hostPressure:()=>"normal",report:(line:string)=>{lines.push(line);},claims:{claim:()=>undefined,release:()=>undefined},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{if((ask.minimumMegabytes??0)>3000)throw new Error("the broker can give at most 3000 MB");return{megabytes:Math.min(ask.megabytes,3000),attach:()=>undefined,grow:async()=>{throw new Error("the broker has no more");},release:()=>undefined};},
  observe:async()=>4490,
  createWorker:(_url:unknown,_data:unknown,env:Record<string,string|undefined>)=>{const listeners:Record<string,(...values:unknown[])=>void>={},fake:Fake={emit:(event,...values)=>listeners[event]?.(...values),env,calls:[]};workers.push(fake);
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},suspend:()=>undefined,resume:()=>undefined,terminate:async()=>0};}});
 const run=pool.run({root:"/tmp/grant-floor-cut"},{onProgress:(_ms:number,detail:any)=>{if(detail?.decision&&String(detail.decision.key).startsWith("cut"))decisions.push(detail.decision);}}).then(value=>value,error=>error);
 for(let tries=0;!lines.some(line=>line.includes("runs alone now"))&&tries<1500;tries++)await wait(10);
 for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
 expect(lines.some(line=>line.includes("runs alone now"))).toBe(true);
 workers.at(-1)!.emit("message",{type:"done",graph:{ok:true}});
 const result:any=await Promise.race([run,wait(15000).then(()=>({code:"HUNG"}))]);await pool.close();
 expect(result).toEqual({graph:{ok:true}});
 expect(decisions.length).toBeGreaterThan(0);for(const decision of decisions)expect(["cut-grant","cut-offered","cut-unmeasured"]).toContain(decision.key);
 const levels=decisions.map(decision=>decision.used);expect(new Set(levels).size,"one cut line per level").toBe(levels.length);
},30000);

test("the six logged re-admissions preserve the measured minimum after a smaller grant",async()=>{
 const expected=fixture.replay.minimumBookings;
 for(const[index,attempt]of fixture.replay.attempts.entries()){
  const{pool,workers,asks}=harness({footprint:attempt.usedMegabytes,grant:attempt.reservedMegabytes,partial:0,growthMaximum:0}),run=pool.run({root:"/tmp/grant-floor-replay-"+index},{});
  for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
  workers[1]!.emit("message",{type:"done",graph:{ok:index}});expect(await run).toEqual({graph:{ok:index}});await pool.close();
  const again=asks.at(-1) as Ask&{floorMegabytes?:number};
  expect(again.minimumMegabytes!,"attempt "+(index+1)+" minimum").toBeGreaterThanOrEqual(expected[index]!);
  expect(again.floorMegabytes!,"attempt "+(index+1)+" floor").toBeGreaterThanOrEqual(expected[index]!);
 }
},60000);

fixture.admissionExpiry.forEach((row,index)=>test(row.name,async()=>{
 const asks:Ask[]=[],workers:Fake[]=[],expiredDurations:number[]=[];let limit=Infinity;
 const source=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(source.status,source.stderr).toBe(0);
 const expected=JSON.parse(source.stdout).admissionExpiry[index];
 expect(growth.headroomBasisPoints).toBe(row.headroomBasisPoints);
 const pool=createSlicePoolV1({reaper,workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:row.hostMegabytes,elasticity,unlearnedMegabytes:2048,marginMegabytes:row.serviceMarginMegabytes,learned:{read:()=>workers.length>0?row.learnedMegabytes:0,write:()=>undefined},
  planGuard:{...guard,settleWaitMilliseconds:20},growth:{...growth,maximum:0,admissionWaitMilliseconds:row.waitMilliseconds},wardenHold:()=>undefined,hostPressure:()=>"normal",report:()=>undefined,claims:{claim:()=>undefined,release:()=>undefined},
  headroom:()=>({limitBytes:limit*MiB,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{
   asks.push(ask);
   if((ask.minimumMegabytes??0)>=expected.measuredMinimum)await new Promise<void>((_done,abort)=>{const begun=performance.now();ask.signal!.addEventListener("abort",()=>{
    expiredDurations.push(performance.now()-begun);
    if(row.changedLimitMegabytes!==null)limit=row.changedLimitMegabytes;
    abort(ask.signal!.reason);
   },{once:true});});
   return {megabytes:asks.length===1?row.reservedMegabytes:row.aloneMegabytes,attach:()=>undefined,grow:async()=>0,release:()=>undefined};
  },
  observe:async()=>row.usedMegabytes,
  createWorker:(_url:unknown,_data:unknown,env:Record<string,string|undefined>)=>{
   const listeners:Record<string,(...values:unknown[])=>void>={},fake:Fake={emit:(event,...values)=>listeners[event]?.(...values),env,calls:[]};
   workers.push(fake);
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:()=>true,suspend:()=>undefined,resume:()=>undefined,terminate:async()=>0};
  }});
 const run=pool.run({root:"/tmp/grant-floor-expiry",grant:row.parent},{}).then(value=>value,error=>error);
 try{
  for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
  expect(workers).toHaveLength(2);
  workers[1]!.emit("message",{type:"done",graph:{ok:true}});
  expect(await run).toEqual({graph:{ok:true}});
  const elapsedAsks=asks.filter(ask=>(ask.minimumMegabytes??0)>=expected.measuredMinimum);
  expect(elapsedAsks.map(ask=>[ask.parentGrant,ask.nestedWaitMilliseconds,ask.megabytes])).toEqual(expected.expiredBookings);
  expect(expiredDurations).toHaveLength(expected.expiredBookings.length);for(const elapsed of expiredDurations)expect(elapsed).toBeGreaterThanOrEqual(row.waitMilliseconds-5);
  expect(asks.at(-1)!.minimumMegabytes!).toBeLessThan(expected.measuredMinimum);
 }finally{await pool.close();}
},10000));

test("cold admission cuts after bounded waits and the deepest floor remains queued until cancellation",async()=>{
 const row=coldAdmission,asks:Ask[]=[],controller=new AbortController();let workers=0;
 using database=new Database(":memory:");const oracle=database.query("WITH RECURSIVE levels(level) AS (SELECT 0 UNION ALL SELECT level+1 FROM levels WHERE level<?1) SELECT CASE WHEN level=0 THEN ?2 ELSE max(?3,CAST((?2+(1 << level)-1)/(1 << level) AS INTEGER)) END AS minimum FROM levels ORDER BY level").all(row.maximumLevel,row.initialMinimum,row.oneOwnerFloor) as {minimum:number}[];expect(oracle.map(value=>value.minimum)).toEqual(row.minimums);
 const pool=createSlicePoolV1({reaper,workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:16384,planLimitMegabytes:Infinity,unlearnedMegabytes:5495,elasticity:{...elasticity,minimumMegabytes:row.initialMinimum,oneOwnerMegabytes:row.oneOwnerFloor},cutPolicy:{...GRAPH_CUT_POLICY_V1,levels:row.maximumLevel},growth:{...growth,maximum:0,admissionWaitMilliseconds:row.waitMilliseconds},planGuard:{...guard,settleWaitMilliseconds:20},wardenHold:()=>undefined,hostPressure:()=>"normal",report:()=>undefined,claims:{claim:()=>undefined,release:()=>undefined},headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{asks.push(ask);return await new Promise((_resolve,reject)=>{if(ask.signal?.aborted)reject(ask.signal.reason);else ask.signal?.addEventListener("abort",()=>reject(ask.signal!.reason),{once:true});});},createWorker:()=>{workers++;throw Error("unfunded worker started");}});
 const pending=pool.run({root:"/tmp/cold-admission"},{signal:controller.signal}).then(value=>value,error=>error);
 try{for(let tries=0;asks.length<row.minimums.length&&tries<300;tries++)await wait(10);expect(asks.map(ask=>ask.minimumMegabytes)).toEqual(row.minimums);await wait(row.deepestObservationMilliseconds);expect(asks).toHaveLength(row.minimums.length);expect(workers).toBe(0);controller.abort(Error("cancel cold queue"));const result:any=await pending;expect(result.message).toContain("cancel cold queue");}
 finally{controller.abort();await pool.close();}
},10000);

test("walk workers reserve from the shared graph budget and release it",()=>{
 const environment={SEMIO_SLICE_LEAN:"off"},small=reserveWalkFarmV1(4,{hostMegabytes:8192,residentMegabytes:2300,environment});
 expect(small.workers).toBe(0);small.release();
 const funded=reserveWalkFarmV1(4,{hostMegabytes:20000,residentMegabytes:2300,environment});
 try{expect(funded.workers).toBeGreaterThan(0);expect(farmReservationsV1().some(row=>row.kind==="walk-farm"&&row.megabytes>0)).toBe(true);}finally{funded.release();}
 expect(farmReservationsV1()).toEqual([]);
});
