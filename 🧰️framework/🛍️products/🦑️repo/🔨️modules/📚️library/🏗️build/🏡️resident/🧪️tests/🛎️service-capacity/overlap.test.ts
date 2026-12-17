import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./overlap.schema.json" with {type:"json"};
import cases from "./overlap.json" with {type:"json"};
import {startServiceCapacityV1,withServiceCapacityV1} from "../../🏛️service/🌐️host/🟨️.mjs";

test("overlapping plans retain capacity until the last settles",async()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");try{for(const row of cases){const answer=db.query("select case when ?1=?2 then 1 else 0 end serve").get(row.starts,row.finishes) as {serve:number};expect(answer.serve,row.name).toBe(row.serve);}}finally{db.close();}
 let done1!:()=>void,done2!:()=>void;const first=new Promise<void>(r=>done1=r),second=new Promise<void>(r=>done2=r),events:string[]=[];
 const capacity={ready:Promise.resolve({SEMIO_HOST_CAPACITY_GRANT:"grant"}),serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}};
 await startServiceCapacityV1(capacity);events.length=0;const planner=withServiceCapacityV1({plan:async(input:{wait:Promise<void>})=>{events.push("plan");await input.wait;}},capacity);
 const a=planner.plan({wait:first}),b=planner.plan({wait:second});for(let i=0;i<20&&events.filter(e=>e==="plan").length<2;i++)await new Promise(resolve=>setImmediate(resolve));expect(events).toEqual(["rebuild","plan","plan"]);done1();await a;expect(events.filter(e=>e==="serve")).toHaveLength(0);done2();await b;expect(events.filter(e=>e==="serve")).toHaveLength(1);
});

test("startup cannot demote an active plan and cancellation does not demote another",async()=>{
 let admit!:()=>void,end!:()=>void;const ready=new Promise<void>(r=>admit=r),gate=new Promise<void>(r=>end=r),events:string[]=[];const capacity={ready,serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}};
 const startup=startServiceCapacityV1(capacity),controller=new AbortController(),planner=withServiceCapacityV1({plan:async(input:{signal?:AbortSignal;wait:Promise<void>})=>{events.push("plan");await input.wait;input.signal?.throwIfAborted();}},capacity);
 const a=planner.plan({signal:controller.signal,wait:gate}),b=planner.plan({wait:gate});admit();await startup;for(let i=0;i<8;i++)await Promise.resolve();expect(events).toEqual(["plan","plan"]);controller.abort(Error("cancelled"));end();await expect(a).rejects.toThrow("cancelled");await b;expect(events).toEqual(["plan","plan","serve"]);
});

test("failed rebuild refuses planning and disabled capacity stays usable",async()=>{
 const events:string[]=[],capacity={ready:Promise.resolve(),serve:async()=>true,rebuild:async()=>false};await startServiceCapacityV1(capacity);const planner=withServiceCapacityV1({plan:async()=>{events.push("plan");}},capacity);await expect(planner.plan({})).rejects.toThrow("refused");expect(events).toEqual([]);
 const bypass={ready:Promise.resolve({}),serve:async()=>false,rebuild:async()=>false};expect(await withServiceCapacityV1({plan:async()=>42},bypass).plan({})).toBe(42);
});

test("an ambiguous serving transition never authorizes planning",async()=>{const capacity={ready:Promise.resolve(),serve:async()=>false,rebuild:async()=>false};await startServiceCapacityV1(capacity);let ran=false;const planner=withServiceCapacityV1({plan:async()=>{ran=true;}},capacity);await expect(planner.plan({})).rejects.toThrow("refused");expect(ran).toBe(false);});

test("cancelling one pending admission preserves the other plan",async()=>{let admit!:()=>void;const ready=new Promise<void>(r=>admit=r),events:string[]=[],capacity={ready,serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}},planner=withServiceCapacityV1({plan:async()=>{events.push("plan");}},capacity),controller=new AbortController();const first=planner.plan({signal:controller.signal}),second=planner.plan({});controller.abort(Error("cancelled"));admit();await expect(first).rejects.toThrow("cancelled");await second;expect(events).toEqual(["plan","serve"]);});

test("cancelled initial wait settles before admission and later demotes the grant",async()=>{let admit!:(value:object)=>void;const ready=new Promise<object>(r=>admit=r),events:string[]=[],capacity={ready,serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}},planner=withServiceCapacityV1({plan:async()=>{events.push("plan");}},capacity),controller=new AbortController(),pending=planner.plan({signal:controller.signal});controller.abort(Error("cancelled"));const settled=await Promise.race([pending.then(()=>"unexpected",()=>"cancelled"),new Promise<string>(resolve=>setTimeout(()=>resolve("blocked"),100))]);expect(settled).toBe("cancelled");expect(events).toEqual([]);admit({SEMIO_HOST_CAPACITY_GRANT:"grant"});for(let i=0;i<20&&!events.includes("serve");i++)await new Promise(resolve=>setImmediate(resolve));expect(events).toEqual(["serve"]);});

test("a cancelled initial waiter cannot demote a surviving waiter",async()=>{let admit!:(value:object)=>void,finish!:()=>void;const ready=new Promise<object>(r=>admit=r),gate=new Promise<void>(r=>finish=r),events:string[]=[],capacity={ready,serve:async()=>{events.push("serve");return true;},rebuild:async()=>{events.push("rebuild");return true;}},planner=withServiceCapacityV1({plan:async()=>{events.push("plan");await gate;}},capacity),controller=new AbortController(),first=planner.plan({signal:controller.signal}),second=planner.plan({});controller.abort(Error("cancelled"));await expect(first).rejects.toThrow("cancelled");admit({SEMIO_HOST_CAPACITY_GRANT:"grant"});for(let i=0;i<20&&!events.includes("plan");i++)await new Promise(resolve=>setImmediate(resolve));expect(events).toEqual(["plan"]);finish();await second;expect(events).toEqual(["plan","serve"]);});

test("last cancelled rebook aborts its owner and waits to demote until it settles",async()=>{let complete!:(value:boolean)=>void,entered!:()=>void;const enteredPromise=new Promise<void>(r=>entered=r),pendingRebuild=new Promise<boolean>(r=>complete=r),events:string[]=[],capacity={ready:Promise.resolve(),serve:async()=>{events.push("serve");return true;},rebuild:async(signal:AbortSignal)=>{signal.addEventListener("abort",()=>events.push("abort"),{once:true});events.push("rebuild");entered();return pendingRebuild;}},planner=withServiceCapacityV1({plan:async()=>{events.push("plan");}},capacity),controller=new AbortController();await startServiceCapacityV1(capacity);events.length=0;const work=planner.plan({signal:controller.signal});await enteredPromise;controller.abort(Error("cancelled"));await expect(work).rejects.toThrow("cancelled");expect(events).toEqual(["rebuild","abort"]);complete(true);for(let i=0;i<20&&!events.includes("serve");i++)await new Promise(resolve=>setImmediate(resolve));expect(events).toEqual(["rebuild","abort","serve"]);});
