/** 🪤 Contract: a load already at its minimum whose measured peak is more than the host capacity broker grants it is never restarted with the same grant for ever: the next admission asks the broker for what the measured peak needs and waits for it like any grant (and the load then finishes), and where the broker can never give that much the load fails fast with a bilingual error that names the measured peak and the cap.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

const elasticity=HOST_POLICY_V1.sliceHostElasticity as {maximumMegabytes:number;hostCapBasisPoints:number;minimumMegabytes:number},guard=HOST_POLICY_V1.slicePlanGuard as {reserveMegabytes:number;ceilingBasisPoints:number;settleWaitMilliseconds:number},MiB=1048576;
const wait=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
type Fake={emit:(event:string,value:unknown)=>void;env:Record<string,string|undefined>};
type Ask={megabytes:number;minimumMegabytes:number};

const harness=(options:{capacity:(asked:number)=>number;peakMegabytes:number|((started:number)=>number);zeroGrowth?:boolean}) => {
 const workers:Fake[]=[],asks:Ask[]=[];let current:Fake|undefined;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,
  planGuard:{...guard,settleWaitMilliseconds:20},...options.zeroGrowth?{growth:{...HOST_POLICY_V1.sliceGrantGrowth,maximum:1,patientDenials:2,cooldownMilliseconds:20,waitMilliseconds:100}}:{},hostPressure:()=>"normal",wardenHold:()=>undefined,report:()=>undefined,
  headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),
  reserve:async({megabytes,minimumMegabytes}:Ask)=>{
   asks.push({megabytes,minimumMegabytes});
   const capacity=options.capacity(asks.length);
   if(capacity<minimumMegabytes)throw Object.assign(new Error("not grantable"),{code:"host-capacity-denied"});
   const given=Math.min(megabytes,capacity);
   return{megabytes:given,attach:()=>undefined,release:()=>undefined,grow:async()=>{if(options.zeroGrowth)return 0;throw new Error("denied");}};
  },
  observe:async()=>typeof options.peakMegabytes==="function"?options.peakMegabytes(workers.length):options.peakMegabytes,
  createWorker:(_url:unknown,_data:unknown,env:Record<string,string|undefined>)=>{const listeners:Record<string,(value:unknown)=>void>={},fake:Fake={emit:(event,value)=>listeners[event]?.(value),env};workers.push(fake);current=fake;
   return{pid:4242,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},send:(message:{type:string})=>{if(message.type==="settle")queueMicrotask(()=>fake.emit("message",{type:"settled"}));return true;},terminate:async()=>0};}});
 const next=async(count:number)=>{for(let tries=0;workers.length<count&&tries<300;tries++)await wait(10);return workers[count-1]!;};
 return{pool,workers,asks,next,current:()=>current};
};

test("zero added growth enters bounded readmission instead of retrying forever",async()=>{
 const{pool,workers,asks,next}=harness({peakMegabytes:started=>started<=1?3471:1800,capacity:()=>2574,zeroGrowth:true}),run=pool.run({root:"/tmp/zero-growth"},{}),second=await next(2);
 try{expect(second).toBeDefined();second.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});expect(asks.length).toBeGreaterThanOrEqual(2);expect(workers.length).toBe(2);}
 finally{await pool.close();await run.catch(()=>undefined);}
},10000);

test("a minimal load measured above its reduced grant is admitted again with its measured peak and finishes",async()=>{
 const{pool,workers,asks,next}=harness({peakMegabytes:3009,capacity:call=>call<=1?2574:6000}),run=pool.run({root:"/tmp/grant-grows"},{});
 await next(1);const second=await next(2);
 second.emit("message",{type:"done",graph:{ok:true}});expect(await run).toEqual({graph:{ok:true}});await pool.close();
 expect(workers.length).toBeLessThanOrEqual(3);
 const last=asks.at(-1)!;expect(last.minimumMegabytes).toBeGreaterThanOrEqual(Math.ceil(3009*10000/11500));
});

test("a minimal load whose peak the broker can never grant fails fast naming the measured peak and the cap, and is not restarted for ever",async()=>{
 const{pool,workers}=harness({peakMegabytes:3009,capacity:()=>2574}),run=pool.run({root:"/tmp/grant-never"},{}),outcome=await Promise.race([run.then(()=>"finished",error=>error as Error),wait(4000).then(()=>"looping")]);
 expect(outcome).not.toBe("looping");expect(outcome).not.toBe("finished");
 const error=outcome as Error;expect(error.message).toContain("3009");expect(error.message).toContain("2574");expect(error.message).toContain("Der Plan kann nicht fortgesetzt werden");
 expect(workers.length,"every cut step was tried before the plan was declared unfundable").toBeGreaterThan(3);expect(workers.length).toBeLessThanOrEqual(10);await pool.close();
});

test("a load that outgrows its grant at a coarse cut is cut again and finishes with the smaller worker, however little the broker can give",async()=>{
 const{pool,workers,asks,next}=harness({peakMegabytes:started=>started<=1?3471:1800,capacity:()=>2574}),run=pool.run({root:"/tmp/cut-before-unfundable"},{});
 await next(1);const second=await next(2);second.emit("message",{type:"done",graph:{ok:true}});
 expect(await run).toEqual({graph:{ok:true}});await pool.close();
 expect(workers.length).toBe(2);expect(asks.length).toBeGreaterThanOrEqual(2);
 expect(second.env).not.toEqual(workers[0]!.env);
});

test("the peak of a worker that was cut is not learned: a smaller worker is not refused for the measurement of the larger one",async()=>{
 const written:number[]=[],{pool,next}=harness({peakMegabytes:started=>started<=1?3471:1800,capacity:()=>2574});
 const again=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,graceMilliseconds:50,sampleMilliseconds:10,heartbeatMilliseconds:30,hostMegabytes:16384,elasticity,unlearnedMegabytes:2048,planGuard:{...guard,settleWaitMilliseconds:20},hostPressure:()=>"normal",wardenHold:()=>undefined,report:()=>undefined,headroom:()=>({limitBytes:Infinity,currentBytes:0,availableBytes:8000*MiB}),learned:{read:()=>0,write:(megabytes:number)=>{written.push(megabytes);}},
  reserve:async({megabytes}:Ask)=>({megabytes:Math.min(megabytes,2574),attach:()=>undefined,release:()=>undefined,grow:async()=>{throw new Error("denied");}}),observe:async()=>3471,
  createWorker:()=>{const listeners:Record<string,(value:unknown)=>void>={};return{pid:1,on:(event:string,listener:(value:unknown)=>void)=>{listeners[event]=listener;},send:()=>true,terminate:async()=>0};}});
 const run=again.run({root:"/tmp/no-stale-peak"},{});await wait(400);
 expect(written).toEqual([]);await again.close();await run.catch(()=>undefined);await pool.close();void next;
});

test("a grant below what the measured peak needs waits for the broker to give the full booking instead of failing, and the load then finishes",async()=>{
 const{pool,workers,asks,next}=harness({peakMegabytes:started=>started<=1?3471:1500,capacity:call=>call===1?2954:call===2?2072:3600}),run=pool.run({root:"/tmp/wait-for-capacity"},{});
 await next(1);const second=await next(2);second.emit("message",{type:"done",graph:{ok:true}});
 expect(await run).toEqual({graph:{ok:true}});await pool.close();
 expect(asks.length).toBeGreaterThanOrEqual(3);expect(asks.at(-1)!.minimumMegabytes).toBeGreaterThanOrEqual(Math.ceil(3471*10000/11500));expect(workers.length).toBe(2);
});
