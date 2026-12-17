import{expect,test}from"bun:test";
import{withSealedPromotionCapacityV1}from"../🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

test("live tooling work runs only while its managed reservation is held",async()=>{
 for(const row of fixture){
  const events:string[]=[],environment={SEMIO_HOST_CAPACITY_GRANT:"parent"},parent={id:"parent",reservedMegabytes:4096,cpu:1};
  const admitted=["granted","work-failed","cancelled"].includes(row.mode)?{jobs:1,megabytes:2048,environment:{SEMIO_HOST_CAPACITY_GRANT:"new"}}:undefined;
  const controller=new AbortController();
  const outcome=withSealedPromotionCapacityV1(environment,()=>{},controller.signal,async current=>{
   events.push("work:"+current.SEMIO_HOST_CAPACITY_GRANT);if(row.mode==="work-failed")throw new Error("fixture work stopped");
  },{declare:()=>true,upgrade:async()=>"held",read:()=>row.mode==="inherited"?parent as never:row.mode==="small"?{...parent,reservedMegabytes:1} as never:undefined,reserve:input=>{
   expect(input.environment?.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();expect(input.megabytes).toBe(2048);
   events.push("reserve");
   if(row.mode==="cancelled")controller.abort();
   return {granted:Promise.resolve(admitted),release:()=>{events.push("release");},ended:async()=>{events.push("ended");},serve:async()=>false,rebuild:async()=>false};
  }});
  if(["refused","small","work-failed","cancelled"].includes(row.mode))await expect(outcome).rejects.toThrow();
  else await outcome;
  expect(events).toEqual(row.events);
 }
});

test("small inherited capture reservation is upgraded before publication",async()=>{
 let size=512,declared=0,worked=false;
 await withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_GRANT:"parent"},()=>{},undefined,async()=>{worked=true;expect(size).toBeGreaterThanOrEqual(2048);},{read:()=>({id:"parent",reservedMegabytes:size,cpu:1}) as never,declare:(_env,need)=>{declared=need;return true},upgrade:async()=>{size=declared;return "upgraded"}});
 expect(declared).toBe(2048);expect(worked).toBe(true);
});

test("undersized standalone grant never enters capture and is released",async()=>{
 let released=false,worked=false;
 await expect(withSealedPromotionCapacityV1({},()=>{},undefined,async()=>{worked=true},{read:()=>undefined,reserve:()=>({granted:Promise.resolve({jobs:1,megabytes:768}),release:()=>{released=true},ended:async()=>{},serve:async()=>false,rebuild:async()=>false})})).rejects.toThrow();
 expect(worked).toBe(false);expect(released).toBe(true);
});
