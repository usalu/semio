/** 🧟️ Contract: the warden collects the orphan state roots by itself, at most once per declared interval, only in enforce mode, never twice at once, and writes what it did.
 * @see ../🎛️controller/🟦️.ts */
import {expect,test} from "bun:test";
import {createDiskWatermarkV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../🟦️.ts";

const G=1024**3,tick=async(controller:ReturnType<typeof createDiskWatermarkV1>,mode:"observe"|"enforce"="enforce")=>{controller.tick(mode);await new Promise<void>(resolve=>setImmediate(resolve));};
const make=(sweep:(signal:AbortSignal)=>Promise<readonly string[]>,at:()=>number,lines:string[])=>createDiskWatermarkV1({policy:{...DISK_WATERMARK_POLICY_V1,reclaimMode:"enforce"},platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:900*G}),now:at,override:()=>({source:"default"}),lease:()=>()=>undefined,write:line=>lines.push(line),publish:()=>{},run:async()=>({exitCode:0}),orphans:{intervalMilliseconds:1000,sweep}});

test("the sweep runs on the first enforce tick, then once per interval, and its lines are written",async()=>{
 let at=0,sweeps=0;const lines:string[]=[],controller=make(async()=>{sweeps++;return["swept "+sweeps];},()=>at,lines);
 await tick(controller);expect(sweeps).toBe(1);expect(lines).toContain("swept 1");
 at=999;await tick(controller);expect(sweeps).toBe(1);
 at=1000;await tick(controller);expect(sweeps).toBe(2);
 await controller.stop();
});

test("observe mode never sweeps, an overlapping sweep is not started twice and a failing sweep does not break the tick",async()=>{
 let at=0,sweeps=0,release=()=>{};const lines:string[]=[];
 const slow=make(()=>{sweeps++;return new Promise<readonly string[]>(done=>{release=()=>done([]);});},()=>at,lines);
 await tick(slow,"observe");expect(sweeps).toBe(0);
 await tick(slow);at=5000;await tick(slow);expect(sweeps).toBe(1);release();await new Promise<void>(resolve=>setImmediate(resolve));
 at=10000;await tick(slow);expect(sweeps).toBe(2);release();
 const failing=make(async()=>{throw new Error("boom");},()=>at,lines);
 await tick(failing);await tick(failing);
 await slow.stop();await failing.stop();
});
