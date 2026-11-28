import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {createSidecarRestartV1,sidecarRestartPolicyForV1} from "../../🟦️.ts";
import type {SidecarWorkV1} from "../../🧰️shared/🟦️.ts";

/** 🫳️ Contract: a ready worker that restarts for new code drains first: the stage in flight is no obstacle (the successor adopts it), a step that cannot be picked up again (storage recovery, cleanup sweep) is waited for up to the drain bound, a burst of edits is one restart, and the restart says all of it in both languages. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const SECOND=1000,policy=sidecarRestartPolicyForV1("ready");
const rig=(work:SidecarWorkV1)=>{
 const root=mkdtempSync(join(tmpdir(),"ready-drain-"));scratch.push(root);
 const file=join(root,"main.ts");mkdirSync(dirname(file),{recursive:true});writeFileSync(file,"export const a=1;\n");
 let clock=1_000_000;const events:string[]=[],lines:string[]=[],timers:{ms:number;run:()=>void}[]=[];
 const restart=createSidecarRestartV1({role:"ready",watch:createSidecarClosureWatchV1([file],[],root),work,policy:{...policy,graceMilliseconds:180_000},begin:()=>events.push("begin"),drain:()=>events.push("drain"),abort:()=>events.push("abort"),write:line=>lines.push(line),now:()=>clock,after:(ms,run)=>{timers.push({ms,run});}});
 return{events,lines,timers,edit:()=>appendFileSync(file,`// ${clock}\n`),advance:(ms:number)=>{clock+=ms;restart.tick();},at:()=>clock};
};

test("ten edits are one restart: the drain starts once, the stage in flight is not waited for, nothing is aborted before the drain says so",()=>{
 const work:SidecarWorkV1={busy:true,restartPending:false},world=rig(work);
 for(let edit=0;edit<10;edit++){world.edit();world.advance(6*SECOND);}
 expect(world.events).toEqual([]);
 for(let tick=0;tick<8;tick++)world.advance(30*SECOND);
 expect(world.events).toEqual(["begin","drain"]);
 expect(world.timers.length).toBe(1);expect(world.timers[0]!.ms,"no wait for the grace of the agent").toBe(0);
 world.timers[0]!.run();
 expect(world.events).toEqual(["begin","drain","abort"]);
});

test("a step in flight is waited for, polled, and abandoned only at the bound, with both languages in the log",()=>{
 const work:SidecarWorkV1={busy:false,running:2,restartPending:false},world=rig(work);
 world.edit();for(let tick=0;tick<8;tick++)world.advance(30*SECOND);
 expect(world.events).toEqual(["begin","drain"]);
 world.timers.shift()!.run();
 expect(world.events,"still two steps").toEqual(["begin","drain"]);expect(world.timers.length).toBe(1);expect(world.timers[0]!.ms).toBe(policy.drainPollMilliseconds!);
 const told=world.lines.find(line=>line.includes("step(s)"))!;
 expect(told).toContain("Schritt(e)");expect(told).toContain("successor");expect(told).toContain("Nachfolger");
 work.running=0;world.timers.shift()!.run();
 expect(world.events).toEqual(["begin","drain","abort"]);
});

test("a step that never ends is handed back at the drain bound and the restart goes on",()=>{
 const work:SidecarWorkV1={busy:false,running:1,restartPending:false},world=rig(work);
 world.edit();for(let tick=0;tick<8;tick++)world.advance(30*SECOND);
 world.timers.shift()!.run();
 for(let polls=0;polls<Math.ceil(policy.drainMaximumMilliseconds!/policy.drainPollMilliseconds!)+2&&!world.events.includes("abort");polls++){world.advance(policy.drainPollMilliseconds!);world.timers.shift()?.run();}
 expect(world.events).toEqual(["begin","drain","abort"]);
 expect(world.lines.some(line=>line.includes("handed back")&&line.includes("zurückgegeben"))).toBe(true);
});

test("the drain bound keeps the reload within the bound of the schema",()=>{
 expect(policy.maximumDeferralMilliseconds+policy.drainMaximumMilliseconds!).toBeLessThanOrEqual(900_000);
});
