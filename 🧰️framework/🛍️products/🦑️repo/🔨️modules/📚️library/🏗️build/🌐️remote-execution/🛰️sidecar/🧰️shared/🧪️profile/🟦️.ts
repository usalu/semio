import {expect,test} from "bun:test";
import {createStallProfilerV1} from "../🟦️.ts";

test("the stall profiler runs only when asked for: the runtime cannot stop it and keeps what it samples, so by default there is none and stalls are reported without frames",async()=>{
 expect(await createStallProfilerV1({})).toBeUndefined();
 expect(await createStallProfilerV1({SEMIO_STALL_PROFILE:"0"})).toBeUndefined();
});

test("with SEMIO_STALL_PROFILE=1 it drains the samples of every call and names what the loop was busy in",async()=>{
 const profile=await createStallProfilerV1({SEMIO_STALL_PROFILE:"1"});
 expect(profile).toBeDefined();
 profile!()();
 const end=Date.now()+300;let sum=0;while(Date.now()<end)sum+=Math.sqrt(sum+1);
 expect(typeof profile!()()).toBe("string");
 expect(sum).toBeGreaterThan(0);
});
