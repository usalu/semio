import{test,expect}from"bun:test";
import{PARENT_MEMORY_EXIT_V1,settleRefusedUnitV1}from"../../🔁️refused-unit/🟦️.ts";

/** 🔁️ Contract: a unit of 2291 MB under a grant of 2282 MB is refused, not run and not failed: it goes to the fleet when a machine takes it, else it is queued again until the grant has grown. */
const ports=(overrides:Partial<Parameters<typeof settleRefusedUnitV1<{status:number}>>[0]>={})=>({first:{status:PARENT_MEMORY_EXIT_V1},attempt:async()=>({status:0}),offload:async()=>undefined,release:()=>undefined,wait:async()=>undefined,pauseMilliseconds:1,cancelled:()=>undefined,report:()=>undefined,...overrides});

test("a refused unit that no machine of the fleet takes is queued again until its grant has grown, then compiles",async()=>{
 let grant=2282,attempts=0,released=0,waits=0;const need=2291;
 const outcome=await settleRefusedUnitV1(ports({attempt:async()=>{attempts++;if(attempts===3)grant=2400;return{status:grant>=need?0:PARENT_MEMORY_EXIT_V1};},release:()=>{released++;},wait:async()=>{waits++;}}));
 expect(outcome.status).toBe(0);expect(attempts).toBe(3);expect(waits).toBe(3);expect(released).toBeGreaterThan(0);
});

test("a refused unit is offloaded when a fleet machine takes it, without another local attempt",async()=>{
 let attempts=0;
 const outcome=await settleRefusedUnitV1(ports({offload:async()=>({status:0}),attempt:async()=>{attempts++;return{status:1};}}));
 expect(outcome.status).toBe(0);expect(attempts).toBe(0);
});

test("only a cancellation ends the wait; any other status of the unit is final",async()=>{
 expect((await settleRefusedUnitV1(ports({cancelled:()=>143}))).status).toBe(143);
 expect((await settleRefusedUnitV1(ports({first:{status:1}}))).status).toBe(1);
 expect((await settleRefusedUnitV1(ports({first:{status:101}}))).status).toBe(101);
});
