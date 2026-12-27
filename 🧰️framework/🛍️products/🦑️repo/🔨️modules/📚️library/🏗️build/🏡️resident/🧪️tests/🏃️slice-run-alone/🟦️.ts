/** 🏃️ Contract: a slice load that is already minimal is never refused only because the capacity broker's spare memory lies below it: when nothing else of the plan runs it is admitted alone with the largest grant the broker can give and may grow under the memory warden up to a hard ceiling (the lesser of 90% of the physical memory and the memory less 2048 MB), says so in English and German, and a load bigger than the machine still fails with the typed `plan-grant-unfundable`.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json `sliceRunAlone` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import Decimal from "decimal.js";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {sliceRunAloneV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import {HostCapacityRefusedV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {HOST_POLICY_V1,renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {GRAPH_MEMORY_POLICY_V1} from "../../../🧠️memory/🟨️.mjs";
import {GRAPH_CUT_POLICY_V1} from "../../../🧠️memory/✂️cut/🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

delete process.env.SEMIO_HOST_CAPACITY;
const MiB=1048576,wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const elasticity=HOST_POLICY_V1.sliceHostElasticity,guard=HOST_POLICY_V1.slicePlanGuard,growth=HOST_POLICY_V1.sliceGrantGrowth;
type Ask={megabytes:number;minimumMegabytes?:number;parentGrant?:string;signal?:AbortSignal};
type Fake={root:string;emit:(event:string,...values:unknown[])=>void;env:Record<string,string|undefined>;calls:string[]};

const harness=(options:{refuse?:Error;hostMegabytes:number;capMegabytes:number;footprint:number;exclusiveDelay?:(signal:AbortSignal|undefined)=>Promise<void>;waitMilliseconds?:number;growthExpiryMilliseconds?:number;maximum?:number;beforeReserve?:(ask:Ask)=>Promise<void>}) => {
 const workers:Fake[]=[],asks:Ask[]=[],lines:string[]=[],decisions:string[]=[];let underfunded=false;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:options.maximum??2,reaper:{reap:async()=>0,killNow:()=>0},graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:options.hostMegabytes,elasticity:options.growthExpiryMilliseconds===undefined?elasticity:{...elasticity,minimumMegabytes:options.capMegabytes},unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},growth:{...growth,patientDenials:0,...options.waitMilliseconds===undefined?{}:{admissionWaitMilliseconds:options.waitMilliseconds},...options.growthExpiryMilliseconds===undefined?{}:{waitMilliseconds:options.growthExpiryMilliseconds}},...options.growthExpiryMilliseconds===undefined?{}:{cutPolicy:{...GRAPH_CUT_POLICY_V1,levels:0}},hostPressure:()=>"normal",wardenHold:()=>undefined,report:(line:string)=>{lines.push(line);},claims:{claim:()=>undefined,release:()=>undefined},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async(ask:Ask)=>{asks.push(ask);if(options.refuse!==undefined)throw options.refuse;await options.beforeReserve?.(ask);if(underfunded&&(ask.minimumMegabytes??0)<=options.capMegabytes)await options.exclusiveDelay?.(ask.signal);if((ask.minimumMegabytes??0)>options.capMegabytes){underfunded=true;throw new Error("the broker can give at most "+options.capMegabytes+" MB");}return{megabytes:Math.min(ask.megabytes,options.capMegabytes),attach:()=>undefined,grow:async(growthAsk:Ask)=>{
   if(options.growthExpiryMilliseconds===undefined)throw new Error("the broker has no more");
   return new Promise<never>((_,reject)=>growthAsk.signal?.addEventListener("abort",()=>reject(growthAsk.signal?.reason),{once:true}));
  },release:()=>undefined};},
  observe:async()=>options.footprint,
  createWorker:(_url:unknown,data:{root:string},env:Record<string,string|undefined>)=>{const listeners:Record<string,(...values:unknown[])=>void>={},calls:string[]=[],fake:Fake={root:data.root,emit:(event,...values)=>listeners[event]?.(...values),env,calls};workers.push(fake);
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},suspend:()=>{calls.push("suspend");},resume:()=>{calls.push("resume");},terminate:async()=>{calls.push("terminate");return 0;}};}});
 return{pool,workers,asks,lines,decisions};
};

test("the verdict equals an independent Python oracle on every language-agnostic case and carries the documented numbers",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as unknown[];
 fixture.verdicts.forEach((row,index)=>{
  const got=sliceRunAloneV1({...row.input,...fixture.policy});
  const wanted=new Decimal(row.input.peakMegabytes).mul(fixture.policy.headroomBasisPoints).div(10000).ceil().toNumber();
  expect(got.wantedMegabytes,row.id+" (decimal.js)").toBe(wanted);
  expect<unknown>(got,row.id).toEqual({alone:row.alone,reason:row.reason,ceilingMegabytes:row.ceilingMegabytes,wantedMegabytes:row.wantedMegabytes});
  expect<unknown>(got,row.id+" (oracle)").toEqual(expected[index]);
 });
});

test("the policy numbers live in the schema and the run-alone message is the same in English and German",()=>{
 expect(HOST_POLICY_V1.sliceRunAlone).toEqual(fixture.policy);
 const text=renderBothV1("host-slice-run-alone",{peak:fixture.messages.peak,cap:fixture.messages.cap,ceiling:fixture.messages.ceiling})!;
 expect(text.en).toBe(fixture.messages.en);expect(text.de).toBe(fixture.messages.de);
});

test("the smallest slice retains its measured peak when growth times out without an offered grant",async()=>{
 const row=fixture.growthExpiry,controller=new AbortController();
 const{pool,workers,lines,asks}=harness({...row,growthExpiryMilliseconds:row.milliseconds});
 const run=pool.run({root:"/tmp/run-alone-growth-expiry"},{signal:controller.signal});
 const settled=run.catch(error=>error);
 try{
  for(let tries=0;!lines.some(line=>line.includes("runs alone now"))&&tries<100;tries++)await wait(10);
  const reason=await Promise.race([settled,wait(10).then(()=>null)]);
  expect(lines.some(line=>line.includes(`measured ${row.footprint} MB`)&&line.includes("runs alone now")),JSON.stringify({reason:String(reason),lines,workers:workers.map(worker=>worker.calls),stats:pool.stats()})).toBe(true);
  expect(asks.at(-1)!.megabytes).toBeGreaterThanOrEqual(Math.ceil(row.footprint*fixture.policy.headroomBasisPoints/10000));
  expect(workers.at(-1)!.calls).not.toContain("terminate");
  workers.at(-1)!.emit("message",{type:"done",graph:{ok:true}});
  expect(await run).toEqual({graph:{ok:true}});
 }finally{controller.abort();await settled;await pool.close();}
},5000);

test("a minimal load measured above what the broker can give runs alone with the largest grant, is not ended for outgrowing it, and the decision is reported in English and German",async()=>{
 const{pool,workers,asks,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:4127}),run=pool.run({root:"/tmp/run-alone"},{});
 for(let tries=0;!lines.some(line=>line.includes("runs alone now"))&&tries<600;tries++)await wait(10);
 expect(lines.some(line=>line.includes("runs alone now")),"English").toBe(true);expect(lines.some(line=>line.includes("läuft jetzt allein")),"German").toBe(true);
 for(let tries=0;tries<100;tries++){const last=workers.at(-1);if(last!==undefined&&asks.length>0&&workers.length>=2)break;await wait(10);}
 const before=pool.stats().overGrant;await wait(300);
 expect(pool.stats().overGrant,"an alone load is not ended again for passing its grant").toBe(before);
 const last=workers.at(-1)!;expect(last.calls).not.toContain("terminate");
 expect(asks.at(-1)!.megabytes,"it asks for what it will take").toBeGreaterThanOrEqual(Math.ceil(4127*HOST_POLICY_V1.sliceRunAlone.headroomBasisPoints/10000));
 expect(asks.at(-1)!.minimumMegabytes!,"and accepts the largest grant the broker can give").toBeLessThanOrEqual(3480);
 expect(Number(last.env[GRAPH_MEMORY_POLICY_V1.budgetEnvironment]),"its own budget follows what it may take, not the grant").toBeGreaterThanOrEqual(Math.floor(Math.ceil(4127*HOST_POLICY_V1.sliceRunAlone.headroomBasisPoints/10000)*GRAPH_MEMORY_POLICY_V1.grantShare));
 last.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
},30000);

test("a load bigger than the machine never runs alone and still fails typed",async()=>{
 const{pool,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:15000}),run=pool.run({root:"/tmp/run-alone-impossible"},{});
 const failure=await Promise.race([run.then(()=>undefined,error=>error),wait(20000).then(()=>({code:"HUNG"}))]);await pool.close();
 expect(failure?.code).not.toBe("HUNG");expect(failure?.code).toBeDefined();
 expect(lines.some(line=>line.includes("runs alone now"))).toBe(false);
},30000);

for(const terminal of [false,true])test(terminal?"a sustained physical refusal ends the exclusive admission":"one exclusive capacity booking keeps its place while reporting wait progress",async()=>{
 const observed:unknown[]=[],ready=Promise.withResolvers<void>(),controller=new AbortController();let bookings=0;
 const {pool,workers,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:4127,waitMilliseconds:50,exclusiveDelay:signal=>{
  bookings++;
  return new Promise<void>((resolve,reject)=>{
   const abort=()=>reject(signal?.reason);
   signal?.addEventListener("abort",abort,{once:true});
   ready.promise.then(()=>terminal?reject(Error("physical memory unreachable")):resolve()).finally(()=>signal?.removeEventListener("abort",abort));
  });
 }});
 const run=pool.run({root:"/tmp/run-alone-expiry"},{signal:controller.signal,onProgress:(_ms:number,detail:any,flag:unknown)=>{if(detail?.decision?.key==="alone-granting")observed.push(flag);}});
 const settled=run.then(()=>undefined,error=>error);
 try{
  for(let tries=0;observed.length<2&&tries<300;tries++)await wait(10);
  expect(lines.some(line=>line.includes("has not granted memory yet")),"English").toBe(true);
  expect(lines.some(line=>line.includes("noch keinen Speicher zugeteilt")),"German").toBe(true);
  expect(observed.length).toBeGreaterThanOrEqual(2);
  expect(observed.every(flag=>flag===false)).toBe(true);
  expect(bookings).toBe(1);
  ready.resolve();
  if(terminal){
   expect(await settled).toMatchObject({code:"plan-grant-unfundable"});
   expect(pool.busy()).toBe(0);
  }else{
   for(let tries=0;workers.length<2&&tries<300;tries++)await wait(10);
   expect(workers.length).toBeGreaterThanOrEqual(2);
   workers.at(-1)!.emit("message",{type:"done",graph:{ok:true}});
   expect(await run).toEqual({graph:{ok:true}});
  }
 }finally{controller.abort(Error("fixture finished"));ready.resolve();await settled;await pool.close();}
},15000);

test("a terminated exclusive worker yields its slot until the retry can be funded",async()=>{
 const row=fixture.restartOrder,ownerAbort=new AbortController(),followerAbort=new AbortController(),entered=Promise.withResolvers<void>(),ready=Promise.withResolvers<void>();
 let deferOwner=false;
 const {pool,workers,lines}=harness({...row,beforeReserve:async ask=>{if(ask.parentGrant==="owner"&&deferOwner){entered.resolve();await ready.promise;}}});
 const owner=pool.run({root:row.owner,grant:"owner"},{signal:ownerAbort.signal});
 let follower:Promise<unknown>|undefined;
 void owner.catch(()=>undefined);
 try{
  for(let tries=0;tries<600;tries++){if(lines.some(line=>line.includes("runs alone now"))&&workers.at(-1)?.root===row.owner&&!workers.at(-1)?.calls.includes("terminate"))break;await wait(10);}
  expect(lines.some(line=>line.includes("runs alone now"))).toBe(true);
  const killed=workers.at(-1)!;
  await wait(50);
  follower=pool.run({root:row.follower},{signal:followerAbort.signal});
  void follower.catch(()=>undefined);
  for(let tries=0;pool.stats().queued!==1&&tries<100;tries++)await wait(10);
  expect(pool.stats().queued).toBe(1);
  const before=workers.length;
  expect(workers.at(-1)?.root).toBe(row.owner);
  deferOwner=true;
  killed.emit("exit",null,"SIGKILL");
  for(let tries=0;workers.length===before&&tries<300;tries++)await wait(10);
  expect(workers[before]?.root).toBe(row.follower);
  workers[before]!.emit("message",{type:"done",graph:{follower:true}});
  expect(await follower).toEqual({graph:{follower:true}});
  await entered.promise;
  expect(pool.stats()).toMatchObject({active:0,queued:1});
  ready.resolve();
  for(let tries=0;workers.length===before+1&&tries<100;tries++)await wait(10);
  const workerOrder=workers.slice(before).map(worker=>worker.root);
  expect(workerOrder).toEqual(row.workerOrder);
  const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle/restart-order.py",import.meta.url))],{input:JSON.stringify(row),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(workerOrder).toEqual(JSON.parse(oracle.stdout));
  workers[before+1]!.emit("message",{type:"done",graph:{owner:true}});
  expect(await owner).toEqual({graph:{owner:true}});
 }finally{
  ready.resolve();ownerAbort.abort();followerAbort.abort();
  await Promise.allSettled(follower===undefined?[owner]:[owner,follower]);
  await pool.close();
 }
},15000);

test("an unmeasured load the broker cannot fund now fails with its real cause, never with a measured need it does not have",async()=>{
 const refusal=new HostCapacityRefusedV1("memoryNeverFits","only 1076 MB can be given now",{en:"only 1076 MB can be given now",de:"jetzt nur 1076 MB"},{capacity:1076}),{pool,lines}=harness({hostMegabytes:16384,capMegabytes:3480,footprint:0,refuse:refusal});
 const failure=await Promise.race([pool.run({root:"/tmp/unmeasured-unfundable"},{}).then(()=>undefined,error=>error),wait(20000).then(()=>({code:"HUNG",message:""}))]);await pool.close();
 expect(failure?.code).toBe("plan-grant-unfundable");
 expect(failure.message).not.toContain("measured 0 MB");expect(failure.message).not.toContain("measured need above");
 expect(failure.message).toContain("not measured yet");expect(failure.message).toContain("nicht gemessen");expect(failure.message).toContain("only 1076 MB can be given now");
 expect(lines.some(line=>line.includes("runs alone now"))).toBe(false);
},30000);
