import {expect,test} from "bun:test";
import {jobPolicyV1} from "../🟦️.ts";
import {createWatchdogLimiterV1} from "../🐕️watchdog/🟦️.ts";

test("the watchdog enforces the observed footprint even when resident memory is below the limit",async()=>{
 const killed:number[]=[],seen:number[]=[],limiter=createWatchdogLimiterV1({table:()=>[{pid:42,ppid:1,kilobytes:1024}],observe:async pid=>{seen.push(pid);return 250;},kill:pid=>killed.push(pid)}),handle=await limiter.create(jobPolicyV1(200,{enforcement:"watchdog"})),breaches:number[]=[];
 handle.onBreach(breach=>breaches.push(breach.peakMegabytes));
 await handle.attach(42);
 expect(seen).toEqual([42]);expect(killed).toEqual([42]);expect(breaches).toEqual([250]);expect(await handle.release()).toEqual({peakMegabytes:250,breached:true});
});

test("an unavailable observation does not fabricate a breach",async()=>{
 const killed:number[]=[],handle=await createWatchdogLimiterV1({table:()=>[],observe:async()=>null,kill:pid=>killed.push(pid)}).create(jobPolicyV1(200,{enforcement:"watchdog"}));
 await handle.attach(42);expect(killed).toEqual([]);expect(await handle.release()).toEqual({peakMegabytes:0,breached:false});
});

test("a late observation cannot kill a released job",async()=>{
 let finish!:(value:number)=>void;
 const killed:number[]=[],handle=await createWatchdogLimiterV1({table:()=>[],observe:()=>new Promise(resolve=>{finish=resolve;}),kill:pid=>killed.push(pid)}).create(jobPolicyV1(200,{enforcement:"watchdog"})),attached=handle.attach(42);
 await handle.release();finish(250);await attached;expect(killed).toEqual([]);
});
