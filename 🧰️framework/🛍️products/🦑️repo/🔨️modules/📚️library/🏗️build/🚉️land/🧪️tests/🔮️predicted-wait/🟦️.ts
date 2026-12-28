import {expect,test} from "bun:test";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landRemoteFleetV1} from "../../🛰️remote/🟦️.ts";

const limits=readLandPolicyV1(),rule=limits.gates.remote,changeset={entries:[],bytes:new Map()} as never,gate={kind:"typecheck" as const,paths:["lib/a.ts"]};
const busy=(retryAfterMilliseconds?:number,reason="no-idle-machine")=>({kind:"local",reason,detail:"No other machine has headroom",...retryAfterMilliseconds===undefined?{}:{retryAfterMilliseconds}});
const done={kind:"done",origin:"g1-m09",exitCode:0,seconds:1,stderr:"",streamed:false,result:{kind:"typecheck",exitCode:0,tail:"clean"}};
const harness=(answers:readonly object[])=>{
 let clock=0,asked=0;const sleeps:number[]=[],notices:string[]=[];
 const offload=(async()=>answers[Math.min(asked++,answers.length-1)]) as never;
 const port=landRemoteFleetV1("/root",{},{offload,now:()=>clock,sleep:async milliseconds=>{sleeps.push(milliseconds);clock+=milliseconds;}},limits);
 return {run:()=>port({gate,changeset,language:"en",notice:line=>notices.push(line)}),sleeps,notices,asked:()=>asked};
};

test("a gate waits for a worker the declared time unless the scheduler predicts no room within it: a prediction beyond the bound runs it here at once, everything else queues it",async()=>{
 expect(rule.waitSeconds,"the blind 600 s wait is gone").toBeLessThanOrEqual(120);
 const far=harness([busy(rule.waitSeconds*1000+1)]);
 expect(await far.run()).toMatchObject({kind:"unavailable",reason:"no-idle-machine"});expect(far.sleeps).toEqual([]);expect(far.asked()).toBe(1);
 const none=harness([busy(),done]);
 expect(await none.run()).toMatchObject({kind:"verdict",worker:"g1-m09",passed:true});
 expect(none.sleeps,"queued at the scheduler, no local polling").toEqual([]);expect(none.asked()).toBe(2);
 const near=harness([busy(20000),busy(5000),done]);
 expect(await near.run()).toMatchObject({kind:"verdict",worker:"g1-m09",passed:true});
 expect(near.sleeps,"a queued ask that comes back busy is repeated at the predicted end").toEqual([5000]);
});

test("the wait stays inside the declared bound when room never comes",async()=>{
 const stubborn=harness([busy(10000)]);
 expect(await stubborn.run()).toMatchObject({kind:"unavailable",reason:"no-idle-machine"});
 expect(stubborn.sleeps.reduce((sum,value)=>sum+value,0)).toBe(rule.waitSeconds*1000);
 const timeout=harness([busy(undefined,"queue-timeout")]);
 expect(await timeout.run()).toMatchObject({kind:"unavailable",reason:"queue-timeout"});
 expect(timeout.sleeps.reduce((sum,value)=>sum+value,0)).toBeLessThanOrEqual(rule.waitSeconds*1000);
});
