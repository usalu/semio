/** 🧪 Fail closed until the owned process tree is actually absent. */
import {test,expect} from "bun:test";
import {awaitOwnedTreeReap,completeOwnedRun} from "./remote-owned-reap-boundary-dec13";
const scope={id:"operation-1"};
test("spawn failure needs no fake process observation",async()=>{
 let touched=false;
 const port={observe:async()=>{touched=true;return {kind:"unavailable" as const}},reap:async()=>{},now:()=>0,wait:async()=>{}};
 expect(await completeOwnedRun({kind:"not-started",result:127},port,10,1)).toBe(127);
 expect(touched).toBe(false);
});
for(const event of ["normal","abort","timeout"])test(event+" waits for post-kill empty tree",async()=>{
 let tick=0,kills=0; const seen=[["root","child"],["child"],[]];
 const port={observe:async()=>({kind:"complete" as const,alive:seen[Math.min(tick,2)]!}),reap:async()=>{kills++},now:()=>tick,wait:async()=>{tick++}};
 expect(await completeOwnedRun({kind:"started",scope,result:event},port,10,1)).toBe(event);
 expect(kills).toBe(1);expect(tick).toBe(2);
});
test("unavailable observation is never treated as no processes",async()=>{
 const port={observe:async()=>({kind:"unavailable" as const}),reap:async()=>{},now:()=>0,wait:async()=>{}};
 await expect(awaitOwnedTreeReap(scope,port,10,1)).rejects.toThrow("unavailable");
});
test("remaining process or failed reap cannot release ownership",async()=>{
 let tick=0;const port={observe:async()=>({kind:"complete" as const,alive:["child"]}),reap:async()=>{},now:()=>tick,wait:async()=>{tick++}};
 await expect(awaitOwnedTreeReap(scope,port,2,1)).rejects.toThrow("deadline");
 const failed={...port,reap:async()=>{throw Error("signal refused")}};
 tick=0;await expect(awaitOwnedTreeReap(scope,failed,2,1)).rejects.toThrow("signal refused");
});
