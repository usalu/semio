/** 📈️ Contract: a slice worker whose process tree passes the memory it was granted is not killed and started again in a loop: the pool books the missing memory beside the grant, holding the worker stopped while the gate answers, and resumes it with the larger grant; a load that was cut `cutsBeforeReadmit` times asks the gate for its measured peak instead of the reduced share it was first admitted with; a worker killed from outside names the grant it had.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json `sliceGrantGrowth` */
import {HostCapacityRefusedV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {SLICE_RECYCLE_POLICY_V1} from "../../../🧠️memory/♻️recycle/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import selectionGrants from "./🧫️selection-grants.json";

delete process.env.SEMIO_HOST_CAPACITY;
const elasticity=HOST_POLICY_V1.sliceHostElasticity as {hostShareBasisPoints:number;maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number;leanBasisPoints:number;measuredBookingBasisPoints:number},guard=HOST_POLICY_V1.slicePlanGuard as {reserveMegabytes:number;ceilingBasisPoints:number;settleWaitMilliseconds:number},growth=HOST_POLICY_V1.sliceGrantGrowth as {standingBasisPoints:number;minimumMegabytes:number;headroomBasisPoints:number;triggerBasisPoints:number;maximum:number;cutsBeforeReadmit:number},MiB=1048576;
const wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
type Fake={emit:(event:string,...values:unknown[])=>void;env:Record<string,string|undefined>;calls:string[]};
type Ask={signal?:AbortSignal;megabytes:number;minimumMegabytes?:number;floorMegabytes?:number;queuedSinceMs?:number;parentGrant?:string};

const harness=(options:{wardenHolds?:(pid:number)=>boolean;short?:boolean;hostMegabytes:number;footprint:(index:number)=>number;grant?:number;extra?:(ask:Ask,index:number)=>Promise<void>;beforeReservation?:(ask:Ask,index:number)=>Promise<void>;refuseFull?:boolean;growth?:Record<string,number>;learned?:{read(scope?:string,kind?:string,exact?:boolean):number;write(megabytes:number,scope?:string):void};watchdog?:{deadMilliseconds:number;goneBoundMilliseconds:number;exitDrainBoundMilliseconds:number}}) => {
 const workers:Fake[]=[],asks:Ask[]=[],released:number[]=[],claimed:{pid:number;grantMegabytes?:number;stopped:boolean;owner?:string}[]=[],freed:number[]=[];
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:options.hostMegabytes,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},...options.watchdog===undefined?{}:{watchdog:options.watchdog},wardenHold:()=>undefined,wardenHolds:options.wardenHolds??(()=>false),awaitCalm:async()=>0,reaper:{reap:async()=>0,killNow:()=>undefined},hostPressure:()=>options.short?"warn":"normal",report:()=>undefined,...options.learned===undefined?{}:{learned:options.learned},...options.growth===undefined?{}:{growth:options.growth},claims:{claim:(pid:number,facts:{grantMegabytes?:number;stopped:boolean;owner?:string})=>{claimed.push({pid,...facts});},release:(pid:number)=>{freed.push(pid);}},
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:(options.short?1000:8000)*MiB}),
  reserve:async(ask:Ask)=>{asks.push(ask);const index=asks.length;await options.beforeReservation?.(ask,index);if(options.refuseFull&&index===1)throw new Error("the minimum never fits");return{megabytes:index===1&&options.grant!==undefined?options.grant:ask.megabytes,attach:()=>undefined,grow:async(more:Ask)=>{asks.push(more);await options.extra?.(more,asks.length);return more.megabytes;},release:()=>{released.push(index);}};},
  observe:async()=>options.footprint(workers.length),
  createWorker:(_url:unknown,_data:unknown,env:Record<string,string|undefined>)=>{const listeners:Record<string,(...values:unknown[])=>void>={},calls:string[]=[],fake:Fake={emit:(event,...values)=>listeners[event]?.(...values),env,calls};workers.push(fake);
   return{pid:4242,on:(event:string,listener:(...values:unknown[])=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},suspend:()=>{calls.push("suspend");},resume:()=>{calls.push("resume");},terminate:async()=>{calls.push("terminate");return 0;}};}});
 const next=async(count:number)=>{for(let tries=0;workers.length<count&&tries<300;tries++)await wait(10);return workers[count-1]!;};
 return{pool,workers,asks,released,claimed,freed,next};
};

test("a worker over its grant books the missing memory beside it, runs on the same process with the larger grant, and is not killed or started again",async()=>{
 const{pool,workers,asks,released,claimed,freed,next}=harness({hostMegabytes:65536,grant:2048,footprint:()=>3500}),run=pool.run({root:"/tmp/grow"},{}),first=await next(1);
 for(let tries=0;asks.length<2&&tries<300;tries++)await wait(10);
 expect(asks.length).toBeGreaterThanOrEqual(2);expect(asks[1]!.megabytes).toBeGreaterThanOrEqual(Math.ceil(3500*growth.headroomBasisPoints/10000)-2048);expect(asks[1]!.megabytes).toBeGreaterThanOrEqual(growth.minimumMegabytes);
 for(let tries=0;!first.calls.includes("resume")&&tries<300;tries++)await wait(10);
 expect(first.calls.slice(0,2)).toEqual(["suspend","resume"]);expect(first.calls).not.toContain("terminate");
 first.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
 expect(workers).toHaveLength(1);expect(pool.stats().overBudget).toBe(0);expect(pool.stats().grown).toBeGreaterThanOrEqual(1);
 for(let tries=0;!released.includes(1)&&tries<300;tries++)await wait(10);
 expect(released,"the growth rides on the one grant: only it is released").toEqual([1]);
 expect(claimed[0],"the warden is told the grant of the worker at its start").toEqual({pid:4242,grantMegabytes:2048,stopped:false,owner:"slice-pool"});
 expect(claimed[1],"and that the pool itself stops it while it waits for more").toMatchObject({stopped:true,grantMegabytes:2048});
 expect(claimed[2]).toMatchObject({stopped:false});expect(claimed[2]!.grantMegabytes!).toBeGreaterThan(2048);
 expect(freed,"the claim ends with the worker").toEqual([4242]);
});

test("while the gate has no room the worker waits stopped in admission: it is neither killed nor resumed before the grant arrives",async()=>{
 let open!:()=>void;const gate=new Promise<void>(resolve=>{open=resolve;});
 const{pool,workers,asks,next}=harness({hostMegabytes:65536,grant:2048,footprint:()=>3500,extra:()=>gate}),run=pool.run({root:"/tmp/wait"},{}),first=await next(1);
 for(let tries=0;asks.length<2&&tries<300;tries++)await wait(10);
 await wait(200);
 expect(first.calls).toEqual(["suspend"]);expect(workers).toHaveLength(1);
 open();for(let tries=0;!first.calls.includes("resume")&&tries<300;tries++)await wait(10);
 expect(first.calls).toEqual(["suspend","resume"]);
 first.emit("message",{type:"done",graph:{}});await run;await pool.close();expect(workers).toHaveLength(1);
});

test("a plan that legitimately needs more than its grant is never failed for it: with no growth left it is ended and admitted again at a booking that holds its footprint, and that admission waits in the queue like any other",async()=>{
 const row=selectionGrants.readmission,seen:Record<string,unknown>[]=[];
 const{pool,asks,workers,next}=harness({hostMegabytes:65536,grant:row.reserved,footprint:()=>row.measured,growth:{...growth,maximum:0}}),run=pool.run({root:"/tmp/readmit-wait"},{onProgress:(_ms:number,detail:any)=>{if(detail?.decision)seen.push(detail.decision);}});
 const last=await next(2);await wait(100);
 expect(workers).toHaveLength(2);last.emit("message",{type:"done",graph:{ok:2}});
 expect(await run).toEqual({graph:{ok:2}});await pool.close();
 expect(pool.stats().overGrant,"the worker that outgrew its booking was ended, the plan was not failed").toBe(1);
 expect(workers[0]!.calls).toContain("terminate");expect(workers[0]!.calls).not.toContain("resume");
 expect(asks[1]!.megabytes,"the second admission books at least the footprint of the first times the headroom").toBeGreaterThanOrEqual(Math.ceil(3000*growth.headroomBasisPoints/10000));
 expect(asks[1]!.minimumMegabytes!,"and waits for the measured requirement with headroom").toBeGreaterThanOrEqual(Math.ceil(3000*growth.headroomBasisPoints/10000));
 const db=new Database(":memory:");
 try{
  const independent=db.query("select case when ?1*10000>?2*11500 then 'readmitted' end decision").get(row.measured,row.reserved)as{decision:string};
  expect(independent.decision).toBe(row.decision);
 }finally{db.close();}
 const decision={key:row.decision,used:row.used,budget:row.budget,kind:String(row.measured),limit:row.reserved};
 expect(seen).toEqual([expect.objectContaining(decision)]);
 const words=renderBothV1("host-slice-owners-"+decision.key,{seconds:1,...decision});
 expect(words.en).toContain("requested a larger reservation (attempt 1 of 1)");
 expect(words.de).toContain("hat eine größere Reservierung angefordert (Versuch 1 von 1)");

},20000);

test("a plan whose footprint is above everything the host can book is not re-admitted for ever: the guard stops at the booking ceiling and the plan guard answers with its typed refusal",async()=>{
 const{pool,asks}=harness({hostMegabytes:16384,grant:1024,footprint:()=>12000,growth:{...growth,maximum:0}}),run=pool.run({root:"/tmp/readmit-ceiling"},{});
 const failure=await Promise.race([run.then(()=>undefined,error=>error),wait(8000).then(()=>({code:"HUNG"}))]);await pool.close();
 if(failure?.code==="HUNG")console.error("DIAG2",asks.length,JSON.stringify(asks.map(ask=>ask.megabytes)),JSON.stringify(pool.stats()));
 expect(failure?.code).not.toBe("plan-grant");expect(failure?.code).not.toBe("HUNG");expect(failure?.code).toBeDefined();expect(asks.length).toBeLessThanOrEqual(12);
},20000);

test("a load cut twice asks the gate for its measured peak, not for the reduced share it was admitted with the first time",async()=>{
 const{pool,workers,asks,next}=harness({hostMegabytes:16384,grant:2048,footprint:index=>index<=growth.cutsBeforeReadmit?10500:3000}),run=pool.run({root:"/tmp/readmit"},{});
 const last=await next(growth.cutsBeforeReadmit+1);last.emit("message",{type:"done",graph:{}});await run;await pool.close();
 const booked=asks.filter(ask=>ask.minimumMegabytes!==undefined);
 const final=asks[asks.length-1]!;
 expect(final.minimumMegabytes!,"the booking is already the full share up front, a re-admission never asks for less").toBeGreaterThanOrEqual(asks[0]!.minimumMegabytes??0);
 expect(final.minimumMegabytes!).toBeGreaterThanOrEqual(Math.min(Math.ceil(Math.ceil(10500/2)*(elasticity.measuredBookingBasisPoints??11500)/10000),Math.floor(16384*elasticity.hostCapBasisPoints/10000))-1);
 expect(final.floorMegabytes).toBe(final.minimumMegabytes);expect(final.queuedSinceMs).toBeDefined();
 expect(workers.length).toBeLessThanOrEqual(growth.cutsBeforeReadmit+2);expect(booked.length).toBeGreaterThan(0);
});

test("a worker killed from outside names the grant it had instead of a limit of zero, and the next worker is admitted at its measured peak",async()=>{
 const{pool,workers,asks,next}=harness({short:true,hostMegabytes:65536,grant:2048,footprint:()=>1500}),cuts:{kind?:string;limit?:number}[]=[],run=pool.run({root:"/tmp/killed"},{onProgress:(_ms:number,detail:any)=>{if(["cut","killed"].includes(detail?.decision?.key))cuts.push(detail.decision);}}),first=await next(1);
 await wait(100);first.emit("exit",null,"SIGKILL");
 const second=await next(2);second.emit("message",{type:"done",graph:{}});await run;await pool.close();
 expect(workers.length).toBe(2);expect(cuts.length).toBeGreaterThan(0);expect(cuts[0]!.limit).toBe(2048);expect(asks.length).toBeGreaterThanOrEqual(2);
});

test("a scope with a measured peak asks for that peak times 1.15 and accepts a lean start derived from it; a scope never measured asks for the plan ceiling but accepts a reduced start",async()=>{
 const reads:(string|undefined)[]=[],{pool,asks,next}=harness({hostMegabytes:65536,footprint:()=>1000,learned:{read:(scope,_kind,exact)=>{reads.push(scope);return exact?0:3000;},write:()=>undefined}}),run=pool.run({root:"/tmp/scope-a"},{}),first=await next(1);
 expect(asks[0]!.minimumMegabytes,"the minimum follows the measured booking, never below the floor").toBe(Math.max(elasticity.minimumMegabytes,Math.ceil(asks[0]!.megabytes*elasticity.leanBasisPoints/10000)));expect(asks[0]!.minimumMegabytes!).toBeLessThan(asks[0]!.megabytes);
 expect(asks[0]!.megabytes,"the measured peak of the scope times 1.15").toBe(Math.ceil(3000*11500/10000));
 expect(reads.every(scope=>scope?.replace("\u0000warm","")==="/tmp/scope-a"),"the peak is read for the scope of the load").toBe(true);
 first.emit("message",{type:"done",graph:{}});await run;await pool.close();
 const fresh=harness({hostMegabytes:65536,footprint:()=>1000}),second=fresh.pool.run({root:"/tmp/never-measured"},{}),again=await fresh.next(1);
 expect(fresh.asks[0]!.megabytes,"a never measured scope of unknown size books the share of the measured available memory beyond the reserve, never below the guess").toBe(Math.max(2048,Math.floor((8000-guard.reserveMegabytes)*elasticity.hostShareBasisPoints/10000)));
 expect(fresh.asks[0]!.minimumMegabytes!,"the start may be reduced and then grows").toBeLessThan(fresh.asks[0]!.megabytes);
 again.emit("message",{type:"done",graph:{}});await second;await fresh.pool.close();
});

test("the peak a load reached is written for its own scope",async()=>{
 const writes:[number,string|undefined][]=[],{pool,next}=harness({hostMegabytes:65536,footprint:()=>1500,learned:{read:()=>0,write:(megabytes,scope)=>{writes.push([megabytes,scope]);}}}),run=pool.run({root:"/tmp/scope-b"},{}),first=await next(1);
 await wait(100);first.emit("message",{type:"done",graph:{}});await run;await pool.close();
 expect(writes.length).toBeGreaterThanOrEqual(1);expect(writes.every(([megabytes,scope])=>megabytes>0&&scope==="/tmp/scope-b")).toBe(true);
});

test("selected graph memory uses its own measured scope",async()=>{
 const root=selectionGrants.workspace,reads:(string|undefined)[]=[],writes:(string|undefined)[]=[];
 const {pool,asks,next}=harness({hostMegabytes:65536,footprint:()=>1000,learned:{
  read:(scope,_kind,exact)=>{reads.push(scope);return exact?0:scope===root?6000:3000;},
  write:(_megabytes,scope)=>{writes.push(scope?.replace("\u0000warm",""));},
 }});
 for(const [index,entry] of selectionGrants.requests.entries()){
  const run=pool.run({root,arguments:entry.arguments},{}),worker=await next(index+1);
  await wait(60);
  worker.emit("message",{type:"done",graph:{}});
  await run;
 }
 await pool.close();
 expect(asks.map(ask=>ask.megabytes)).toEqual(selectionGrants.requests.map(entry=>entry.expectedMegabytes));
 expect(new Set(writes).size).toBe(3);
 expect(writes.at(-1)).toBe(root);
 expect(writes.every(scope=>reads.includes(scope))).toBe(true);
});

test("a larger selected graph rebooks capacity before its worker starts",async()=>{
 let startReservation!:()=>void,finishReservation!:()=>void;
 let firstScope:string|undefined;
 const started=new Promise<void>(resolve=>{startReservation=resolve;}),waiting=new Promise<void>(resolve=>{finishReservation=resolve;});
 const root=selectionGrants.workspace,{pool,asks,next,released,workers}=harness({
  hostMegabytes:65536,footprint:()=>1000,
  beforeReservation:async(_ask,index)=>{if(index===1){startReservation();await waiting;}},
  learned:{read:(scope,_kind,exact)=>{if(exact)return 0;firstScope??=scope;return scope===firstScope?3000:5000;},write:()=>undefined},
 });
 const first=pool.run({root,arguments:selectionGrants.requests[0]!.arguments,grant:"cad-grant"},{});
 await started;
 const second=pool.run({root,arguments:selectionGrants.requests[1]!.arguments,grant:"assets-grant"},{});
 finishReservation();
 const worker=await next(1);
 const releasedBeforeStart=[...released];
 worker.emit("message",{type:"done",graph:{}});
 const [firstResult,secondResult]=await Promise.all([first,second]);
 await pool.close();
 for(let tries=0;!released.includes(2)&&tries<300;tries++)await wait(10);
 expect(asks.map(ask=>ask.megabytes)).toEqual(selectionGrants.coalescedMegabytes);
 expect(asks.map(ask=>ask.parentGrant)).toEqual(["cad-grant",undefined]);
 expect(releasedBeforeStart).toEqual([1]);
 expect(workers).toHaveLength(1);
 expect(firstResult).toEqual(secondResult);
 expect(released).toEqual([1,2]);
});

test("when the gate refuses the full booking the load falls back to the smaller booking and the grant growth keeps working",async()=>{
 const{pool,asks,next,workers}=harness({hostMegabytes:65536,footprint:()=>1000,refuseFull:true,learned:{read:()=>3000,write:()=>undefined}}),run=pool.run({root:"/tmp/fallback"},{}),first=await next(1);
 expect(asks[0]!.minimumMegabytes!).toBeLessThan(asks[0]!.megabytes);
 expect(asks[1]!.minimumMegabytes!,"the second ask accepts a reduced share").toBeLessThan(asks[1]!.megabytes);
 expect(pool.stats().bookedSmaller).toBe(1);
 first.emit("message",{type:"done",graph:{}});await run;await pool.close();expect(workers).toHaveLength(1);
});

test("the grant of a read stands at its measured peak: the first growth asks the gate once for the learned farm peak instead of one small step per outgrown grant, and a read with no history grows by the headroom step as before",async()=>{
 const peak=6000,learned={read:()=>peak,write:()=>undefined};
 const known=harness({hostMegabytes:65536,grant:2048,footprint:()=>3500,learned}),run=known.pool.run({root:"/tmp/standing"},{}),first=await known.next(1);
 for(let tries=0;known.asks.length<2&&tries<300;tries++)await wait(10);
 expect(known.asks[1]!.megabytes).toBeGreaterThanOrEqual(Math.ceil(peak*growth.standingBasisPoints/10000)-2048);
 expect(known.asks[1]!.megabytes).toBeGreaterThan(Math.ceil(3500*growth.headroomBasisPoints/10000)-2048);
 first.emit("message",{type:"done",graph:{}});await run;await known.pool.close();
 const fresh=harness({hostMegabytes:65536,grant:2048,footprint:()=>3500}),again=fresh.pool.run({root:"/tmp/standing-fresh"},{}),second=await fresh.next(1);
 for(let tries=0;fresh.asks.length<2&&tries<300;tries++)await wait(10);
 expect(fresh.asks[1]!.megabytes).toBe(Math.ceil(3500*growth.headroomBasisPoints/10000)-2048);
 second.emit("message",{type:"done",graph:{}});await again;await fresh.pool.close();
});

test("a growth that the gate cannot answer never lets the worker run on above its grant: after the declared wait it is ended and admitted again with the booking its footprint needs (no deadlock between two planners, no memory the gate does not know)",async()=>{
 const{pool,workers,asks,next}=harness({hostMegabytes:65536,grant:2048,footprint:index=>index<2?3500:1000,growth:{...growth,waitMilliseconds:150,cooldownMilliseconds:60000,patientDenials:0},extra:(ask,index)=>index===2?new Promise((_resolve,reject)=>{ask.signal?.addEventListener("abort",()=>reject(ask.signal?.reason),{once:true});}):Promise.resolve()}),run=pool.run({root:"/tmp/deadlock"},{}),first=await next(1);
 const second=await next(2);
 expect(first.calls[0]).toBe("suspend");expect(first.calls).toContain("terminate");
 expect(asks[2]!.megabytes,"the admission of the second worker books what the first one needed").toBeGreaterThanOrEqual(Math.ceil(3500*growth.headroomBasisPoints/10000));
 second.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await pool.close();
 expect(workers).toHaveLength(2);expect(pool.stats().overGrant).toBe(1);
});


test("a scope whose earlier load finished books the peak measured for warm loads and learns the next peak under the warm scope; one without a warm peak books the cold peak",async()=>{
 const writes:[number,string|undefined][]=[],store=new Map<string,number>([["/tmp/warm-a",6000],["/tmp/warm-a\u0000warm",2600],["/tmp/warm-b",3000]]);
 const learned={read:(scope?:string,_kind?:string,exact?:boolean)=>store.get(scope??"")??(exact?0:0),write:(megabytes:number,scope?:string)=>{writes.push([megabytes,scope]);}};
 const first=harness({hostMegabytes:65536,footprint:()=>800,learned}),run=first.pool.run({root:"/tmp/warm-a"},{}),worker=await first.next(1);
 expect(first.asks[0]!.megabytes,"the warm peak times the booking margin, not the cold peak").toBe(Math.ceil(2600*elasticity.measuredBookingBasisPoints/10000));
 await wait(100);worker.emit("message",{type:"done",graph:{}});await run;await first.pool.close();
 expect(writes.length).toBeGreaterThanOrEqual(1);expect(writes.every(([megabytes,scope])=>megabytes>0&&scope==="/tmp/warm-a\u0000warm")).toBe(true);
 const second=harness({hostMegabytes:65536,footprint:()=>800,learned}),again=second.pool.run({root:"/tmp/warm-b"},{}),other=await second.next(1);
 expect(second.asks[0]!.megabytes,"no warm peak yet: the cold peak").toBe(Math.ceil(3000*elasticity.measuredBookingBasisPoints/10000));
 other.emit("message",{type:"done",graph:{}});await again;await second.pool.close();
});

test("a replacement worker is booked at least at the grant that keeps the heap cap above the heap that ended its predecessor, never at the warm peak",async()=>{
 const writes:[number,string|undefined][]=[],store=new Map<string,number>([["/tmp/rep-a",3000],["/tmp/rep-a\u0000warm",2600]]);
 const learned={read:(scope?:string,_kind?:string,exact?:boolean)=>store.get(scope??"")??(exact?0:0),write:(megabytes:number,scope?:string)=>{writes.push([megabytes,scope]);}};
 const h=harness({hostMegabytes:65536,footprint:()=>800,learned}),run=h.pool.run({root:"/tmp/rep-a"},{}),first=await h.next(1);
 expect(h.asks[0]!.megabytes,"the first worker books the warm peak").toBe(Math.ceil(2600*elasticity.measuredBookingBasisPoints/10000));
 first.emit("message",{type:"recycle",state:{recycles:1,round:0,passes:0,owners:20,heapMegabytes:2000}});
 const second=await h.next(2);
 const floor=Math.ceil(Math.ceil(2000*SLICE_RECYCLE_POLICY_V1.needHeadroomBasisPoints/10000)*10000/SLICE_RECYCLE_POLICY_V1.grantHeapShareBasisPoints);
 expect(h.asks[h.asks.length-1]!.megabytes,"the replacement books the floor, not the warm peak").toBeGreaterThanOrEqual(floor);
 expect(writes.every(([,scope])=>scope==="/tmp/rep-a"),"the replacement runs and learns under the cold scope; the worker ended by a recycle taught nothing").toBe(true);
 second.emit("message",{type:"done",graph:{}});await run;await h.pool.close();
});

test("when the gate refuses a replacement booking the work is cut deeper and booked smaller, down to what the host offers, instead of failing the read",async()=>{
 const offered=1500,store=new Map<string,number>([["/tmp/cut-a",3000]]);
 const learned={read:(scope?:string)=>store.get(scope??"")??0,write:()=>undefined};
 const h=harness({hostMegabytes:65536,footprint:()=>800,learned,beforeReservation:async (ask,index)=>{if(index>1&&(ask.minimumMegabytes??ask.megabytes)>offered)throw new Error("the host offers "+offered+" MB above the floor");}});
 const run=h.pool.run({root:"/tmp/cut-a"},{}),first=await h.next(1);
 first.emit("message",{type:"recycle",state:{recycles:1,round:0,passes:0,owners:20,heapMegabytes:2000}});
 const second=await h.next(2);
 const refused=h.asks.filter(ask=>(ask.minimumMegabytes??ask.megabytes)>offered).length;
 expect(refused,"the full replacement booking was refused at least once").toBeGreaterThan(0);
 expect(Math.min(...h.asks.slice(1).map(ask=>ask.minimumMegabytes??ask.megabytes)),"a smaller booking was asked after the refusal").toBeLessThanOrEqual(offered);
 second.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await h.pool.close();
});

test("a refusal at the last cut level still fails, because not even one owner fits",async()=>{
 const store=new Map<string,number>([["/tmp/cut-b",3000]]);
 const learned={read:(scope?:string)=>store.get(scope??"")??0,write:()=>undefined};
 const h=harness({hostMegabytes:65536,footprint:()=>800,learned,beforeReservation:async (ask,index)=>{if(index>1)throw new Error("the host offers nothing");}});
 const run=h.pool.run({root:"/tmp/cut-b"},{}).catch(error=>error as Error);
 const first=await h.next(1);
 first.emit("message",{type:"recycle",state:{recycles:1,round:0,passes:0,owners:20,heapMegabytes:2000}});
 const failure=await run;expect(failure).toBeInstanceOf(Error);await h.pool.close();
});

for(const[kind,key]of[["memoryNeverFits","capacity"],["memoryUnreachable","capacity"],["growthExceedsHost","reach"]]as const)test("a typed refusal of the gate ("+kind+") names what the host can give and the pool cuts to fit it, reading the values and never the text",async()=>{
 const offered=1000,store=new Map<string,number>([["/tmp/cut-"+kind,3000]]);
 const learned={read:(scope?:string)=>store.get(scope??"")??0,write:()=>undefined};
 const refuse=(needed:number)=>new HostCapacityRefusedV1(kind,"not the text the pool may read",Object.freeze({en:"x",de:"y"}),Object.freeze({operation:"graph.host.plan",minimum:needed,total:16384,floor:3276,capacity:key==="capacity"?offered:999999,needed,spare:950,...key==="reach"?{wanted:needed,reach:offered,unmanaged:12158}:{}}));
 const fits=(ask:{megabytes:number;minimumMegabytes?:number})=>(ask.minimumMegabytes??ask.megabytes)<=offered;
 if(key==="capacity"){
  const h=harness({hostMegabytes:65536,footprint:()=>800,learned,beforeReservation:async (ask,index)=>{if(index>1&&!fits(ask))throw refuse(ask.minimumMegabytes??ask.megabytes);}});
  const run=h.pool.run({root:"/tmp/cut-"+kind},{}),first=await h.next(1);
  first.emit("message",{type:"recycle",state:{recycles:1,round:0,passes:0,owners:20,heapMegabytes:4013}});
  const second=await h.next(2);
  expect(h.asks.filter((ask,index)=>index>0&&fits(ask)).length,"a booking within the capacity the refusal named was asked").toBeGreaterThan(0);
  expect(h.asks.filter((ask,index)=>index>0&&!fits(ask)).length,"one refusal per cut step needed, not one per level").toBeLessThanOrEqual(3);
  second.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await h.pool.close();
 }else{
  const h=harness({hostMegabytes:65536,grant:2048,footprint:index=>index<2?3500:800,extra:async()=>{throw refuse(3500);}});
  const run=h.pool.run({root:"/tmp/cut-"+kind},{}),first=await h.next(1);
  const second=await h.next(2);
  expect(first.env.SEMIO_GRAPH_CUT_CONCURRENCY,"the first worker is not cut").toBeUndefined();
  expect(Number(second.env.SEMIO_GRAPH_CUT_CONCURRENCY),"the refusal named a reach below the need: cut by the doublings between them").toBeLessThanOrEqual(2);
  second.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await h.pool.close();
 }
});

test("a worker the warden paused is waiting, not dead: it is never respawned or ended however long it stays silent, and it finishes when it is resumed",async()=>{
 const h=harness({hostMegabytes:65536,footprint:()=>800,watchdog:{deadMilliseconds:40,goneBoundMilliseconds:200,exitDrainBoundMilliseconds:20}});
 const run=h.pool.run({root:"/tmp/paused"},{}),first=await h.next(1);
 await wait(600);
 expect(h.workers,"no second worker was started").toHaveLength(1);expect(first.calls,"the paused worker was not terminated").not.toContain("terminate");
 first.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await h.pool.close();
});

test("a worker killed by the warden within its grant is restarted at the same cut once, and cut one level when the same cut is killed again",async()=>{
 const h=harness({hostMegabytes:65536,footprint:()=>800}),run=h.pool.run({root:"/tmp/killed"},{}),first=await h.next(1);
 first.emit("exit",null,"SIGKILL");const second=await h.next(2);
 expect(second.env.SEMIO_GRAPH_CUT_CONCURRENCY,"the first kill restarts at the same cut").toBeUndefined();
 second.emit("exit",null,"SIGKILL");const third=await h.next(3);
 expect(Number(third.env.SEMIO_GRAPH_CUT_CONCURRENCY),"the second kill at the same cut cuts one level").toBe(4);
 third.emit("message",{type:"done",graph:{ok:1}});expect(await run).toEqual({graph:{ok:1}});await h.pool.close();
});

test("a worker the warden holds stopped is not continued by the pool when its growth ends, and is continued once the warden has let go and nothing else holds it",async()=>{
 let warden=true,open!:()=>void;const gate=new Promise<void>(resolve=>{open=resolve;});
 const{pool,asks,next}=harness({hostMegabytes:65536,grant:2048,footprint:()=>3500,extra:()=>gate,wardenHolds:()=>warden}),run=pool.run({root:"/tmp/warden-holds"},{}),first=await next(1);
 for(let tries=0;asks.length<2&&tries<300;tries++)await wait(10);
 open();await wait(200);
 expect(first.calls,"the pool lifted its own hold while the warden holds the worker: no continue is sent").toEqual(["suspend"]);
 warden=false;for(let tries=0;!first.calls.includes("resume")&&tries<300;tries++)await wait(10);
 expect(first.calls,"the warden let go and the pool holds nothing: the worker continues, once").toEqual(["suspend","resume"]);
 first.emit("message",{type:"done",graph:{}});await run;await pool.close();
});

test("the pool finishing a worker the warden holds stopped sends no continue, and only the pool's own reasons stop it more than once",async()=>{
 const{createProcessHoldsV1}=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏯️resume/🟦️.ts");
 const sent:string[]=[];let warden=true;
 const holds=createProcessHoldsV1({stop:()=>sent.push("stop"),resume:()=>sent.push("resume"),foreign:()=>warden});
 holds.hold("growth");holds.hold("parked");holds.hold("parked");
 expect(sent).toEqual(["stop"]);
 expect(holds.lift("growth")).toBe("own");expect(holds.lift("parked")).toBe("own");
 expect(holds.liftAll(),"finishing lifts every own hold but the warden still holds").toBe("warden");
 expect(sent).toEqual(["stop"]);
 expect(holds.reconcile()).toBe("warden");warden=false;
 expect(holds.reconcile()).toBe("resumed");expect(holds.reconcile()).toBe("none");
 expect(sent).toEqual(["stop","resume"]);
 expect(holds.lift("never-held")).toBe("none");
});

test("a worker ended for growing past its grant teaches the measured footprint, so the next read books it up front instead of growing from the small first booking in stopped steps",async()=>{
 const writes:[number,string|undefined][]=[],{pool,next}=harness({hostMegabytes:65536,grant:2048,footprint:index=>index<2?3500:1000,growth:{...growth,waitMilliseconds:150,cooldownMilliseconds:60000,patientDenials:0},learned:{read:()=>0,write:(megabytes,scope)=>{writes.push([megabytes,scope]);}},extra:(ask,index)=>index===2?new Promise((_resolve,reject)=>{ask.signal?.addEventListener("abort",()=>reject(ask.signal?.reason),{once:true});}):Promise.resolve()}),run=pool.run({root:"/tmp/teach"},{}),first=await next(1);
 const second=await next(2);
 expect(first.calls).toContain("terminate");
 expect(writes.some(([megabytes])=>megabytes>=3500),JSON.stringify(writes)).toBe(true);
 second.emit("message",{type:"done",graph:{ok:1}});await run;await pool.close();
});

test("a never measured scope of known size books at least the share of the measured available memory, not the stale per-project formula: 356 projects were booked 1936 MB and grew in seven stopped steps to 7142 MB",async()=>{
 const{pool,asks,next}=harness({hostMegabytes:65536,footprint:()=>1000}),run=pool.run({root:"/tmp/known-size",closureProjects:356},{}),first=await next(1);
 const formula=512+356*4,share=Math.floor((8000-guard.reserveMegabytes)*elasticity.hostShareBasisPoints/10000);
 expect(asks[0]!.megabytes).toBe(Math.max(formula,share,2048));
 expect(asks[0]!.megabytes).toBeGreaterThan(formula);
 first.emit("message",{type:"done",graph:{}});await run;await pool.close();
});
