import{expect,test}from"bun:test";
import{withSealedPromotionCapacityV1}from"../🟦️.ts";
import{sealedPolicyV1}from"../../../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

test("live tooling work runs only while its managed reservation is held",async()=>{
 for(const row of fixture){
  const events:string[]=[],environment={SEMIO_HOST_CAPACITY_GRANT:"parent",SEMIO_HOST_CAPACITY_HANDOVER:"other-job"},parent={id:"parent",reservedMegabytes:4096,cpu:1};
  const admitted=["granted","work-failed","cancelled"].includes(row.mode)?{jobs:1,megabytes:5120,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}:row.mode==="unmanaged"?{jobs:1,megabytes:5120}:undefined;
  const controller=new AbortController();
  const outcome=withSealedPromotionCapacityV1(environment,()=>{},controller.signal,async current=>{
   events.push("work:"+current.SEMIO_HOST_CAPACITY_GRANT);if(row.mode==="work-failed")throw new Error("fixture work stopped");
  },{declare:()=>true,upgrade:async()=>"held",read:()=>row.mode==="inherited"?parent as never:row.mode==="small"?{...parent,reservedMegabytes:1} as never:undefined,reserve:input=>{
   expect(input.environment?.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();expect(input.environment?.SEMIO_HOST_CAPACITY_HANDOVER).toBeUndefined();expect(input.megabytes).toBe(sealedPolicyV1.promotion.verify.publicationMegabytes);
   events.push("reserve");
   if(row.mode==="cancelled")controller.abort();
   return {granted:Promise.resolve(admitted),release:()=>{events.push("release");},ended:async()=>{events.push("ended");},serve:async()=>false,rebuild:async()=>false};
  }});
  if(["refused","unmanaged","small","work-failed","cancelled"].includes(row.mode))await expect(outcome).rejects.toThrow();
  else await outcome;
  expect(events).toEqual(row.events);
 }
});

test("small inherited capture reservation is upgraded before publication",async()=>{
 let size=512,declared=0,worked=false;
 await withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_GRANT:"parent"},()=>{},undefined,async()=>{worked=true;expect(size).toBe(1024);},{size:()=>({megabytes:2048,segmentMegabytes:1024,capMegabytes:2048,basis:"learned"}),read:()=>({id:"parent",reservedMegabytes:size,cpu:1}) as never,declare:(_env,need)=>{declared=need;return true},upgrade:async()=>{size=declared;return "upgraded"}});
 expect(declared).toBe(1024);expect(worked).toBe(true);
});

test("undersized standalone grant never enters capture and is released",async()=>{
 let released=false,worked=false;
 await expect(withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{worked=true},{read:()=>undefined,reserve:()=>({granted:Promise.resolve({jobs:1,megabytes:768}),release:()=>{released=true},ended:async()=>{},serve:async()=>false,rebuild:async()=>false})})).rejects.toThrow();
 expect(worked).toBe(false);expect(released).toBe(true);
});

test("abort retains an admitted grant until the active work settles",async()=>{
 const stop=new AbortController();let held=false,entered!:()=>void,finish!:()=>void;
 const started=new Promise<void>(done=>{entered=done;}),settle=new Promise<void>(done=>{finish=done;});
 const task=withSealedPromotionCapacityV1({},()=>{},stop.signal,async(_environment,signal)=>{entered();await settle;expect(held).toBe(true);signal.throwIfAborted();},{read:()=>undefined,reserve:input=>{
  expect(input.retainReservation).toBe(true);held=true;input.signal?.addEventListener("abort",()=>{if(!input.retainReservation)held=false;});
  return{granted:Promise.resolve({jobs:1,megabytes:5120,environment:{SEMIO_HOST_CAPACITY_GRANT:"fixture"}}),release:()=>{held=false;},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};
 }});
 await started;stop.abort();expect(held).toBe(true);finish();await expect(task).rejects.toThrow();expect(held).toBe(false);
});

test("cooperative guard keeps its fresh grant until rollback settles",async()=>{
 let held=false,closed=false,enter!:()=>void,finish!:()=>void;const entered=new Promise<void>(done=>{enter=done;}),settling=new Promise<void>(done=>{finish=done;}),stop=new AbortController();
 const action=withSealedPromotionCapacityV1({},()=>{},undefined,async(_env,signal)=>{enter();await settling;expect(held).toBe(true);signal.throwIfAborted();},{read:()=>undefined,reserve:()=>({granted:Promise.resolve({jobs:1,megabytes:5120,environment:{SEMIO_HOST_CAPACITY_GRANT:"fixture"}}),release:()=>{held=false;},ended:async()=>{},serve:async()=>false,rebuild:async()=>false}),guard:async()=>{held=true;return{signal:stop.signal,close:()=>{closed=true;}};}});
 await entered;stop.abort(Error("memory"));expect(held).toBe(true);expect(closed).toBe(false);finish();await expect(action).rejects.toThrow("memory");expect(held).toBe(false);expect(closed).toBe(true);
});

test("a late cancellation preserves the result of a completed publication",async()=>{
 const stop=new AbortController();let released=false,closed=false;
 const result=await withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{stop.abort(Error("memory"));return "committed";},{read:()=>undefined,reserve:()=>({granted:Promise.resolve({jobs:1,megabytes:5120,environment:{SEMIO_HOST_CAPACITY_GRANT:"fixture"}}),release:()=>{released=true;},ended:async()=>{},serve:async()=>false,rebuild:async()=>false}),guard:async()=>({signal:stop.signal,close:()=>{closed=true;}})});
 expect(result).toBe("committed");expect(released).toBe(true);expect(closed).toBe(true);
});

test("the tooling reservation is the size the machine learned",async()=>{
 const sizes:number[]=[];
 for(const megabytes of[5120,4435])await withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{},{read:()=>undefined,size:(_directory,_environment,flat)=>{expect(flat).toBe(sealedPolicyV1.promotion.verify.publicationMegabytes);return{megabytes,segmentMegabytes:2048,capMegabytes:megabytes,basis:"learned"};},reserve:input=>{sizes.push(input.megabytes!);return {granted:Promise.resolve({jobs:1,megabytes:input.megabytes!,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}),release:()=>{},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};}});
 expect(sizes).toEqual([5120,4435]);
});
