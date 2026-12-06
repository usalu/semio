/** 🧪️ A cache image that cannot grow because of the host disk reserve first collects the reclaimable repo cache, then plans once more. */
import{expect,test}from"bun:test";
import{growElasticImageForHeadroomV1}from"../🟦️.ts";

const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined} as never;
const shortfall={requiredBytes:1073741824,availableBytes:870772736};
const refuse=(reason:string)=>({kind:"refuse",reason,needBytes:1,hostFreeBytes:11e9,imageMaximumBytes:34359738368}) as never;

test("a host-free refusal triggers one collection and a second plan that admits",async()=>{
 const events:string[]=[],plans=[refuse("host-free"),{kind:"admit"} as never];
 await growElasticImageForHeadroomV1("/w",control,"graph",shortfall,{reclaim:async()=>{events.push("reclaim");},plan:()=>{events.push("plan");return plans.shift()!;}});
 expect(events).toEqual(["plan","reclaim","plan"]);
});

test("a refusal that survives the collection is thrown with both languages, and the collection runs once",async()=>{
 let reclaims=0;
 const failure=await growElasticImageForHeadroomV1("/w",control,"graph",shortfall,{reclaim:async()=>{reclaims++;},plan:()=>refuse("host-free")}).then(()=>undefined,error=>error);
 expect(reclaims).toBe(1);expect(failure.code).toBe("elastic-headroom-refused");expect(failure.en.length).toBeGreaterThan(0);expect(failure.de.length).toBeGreaterThan(0);
});

test("other refusals never collect, and a failing collection does not hide the refusal",async()=>{
 let reclaims=0;
 const maximum=await growElasticImageForHeadroomV1("/w",control,"graph",shortfall,{reclaim:async()=>{reclaims++;},plan:()=>refuse("image-maximum")}).then(()=>undefined,error=>error);
 expect(maximum.code).toBe("elastic-headroom-refused");expect(reclaims).toBe(0);
 const broken=await growElasticImageForHeadroomV1("/w",control,"graph",shortfall,{reclaim:async()=>{throw Error("gc failed");},plan:()=>refuse("host-free")}).then(()=>undefined,error=>error);
 expect(broken.code).toBe("elastic-headroom-refused");
});
