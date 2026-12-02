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

test("a gate waits for a worker only when the scheduler predicts one frees room within the declared wait: no prediction runs it here at once, a prediction beyond the bound too, and a near one is waited for until its end at the most",async()=>{
 expect(rule.waitSeconds,"the blind 600 s wait is gone").toBeLessThanOrEqual(60);
 const none=harness([busy()]);
 expect(await none.run()).toMatchObject({kind:"unavailable",reason:"no-idle-machine"});
 expect(none.sleeps,"nobody is predicted to free room: no wait").toEqual([]);expect(none.asked()).toBe(1);
 const far=harness([busy(rule.waitSeconds*1000+1)]);
 expect(await far.run()).toMatchObject({kind:"unavailable",reason:"no-idle-machine"});expect(far.sleeps).toEqual([]);
 const near=harness([busy(20000),busy(5000),done]);
 expect(await near.run()).toMatchObject({kind:"verdict",worker:"g1-m09",passed:true});
 expect(near.sleeps,"at most the poll step, at most the predicted end").toEqual([Math.min(rule.pollSeconds*1000,20000),5000]);
 expect(near.notices).toHaveLength(2);
});

test("a queue timeout without a prediction is not waited for either, and the wait stays inside the declared bound when the prediction never comes true",async()=>{
 const timeout=harness([busy(undefined,"queue-timeout")]);
 expect(await timeout.run()).toMatchObject({kind:"unavailable",reason:"queue-timeout"});expect(timeout.sleeps).toEqual([]);
 const stubborn=harness([busy(10000)]);
 expect(await stubborn.run()).toMatchObject({kind:"unavailable",reason:"no-idle-machine"});
 expect(stubborn.sleeps.reduce((sum,value)=>sum+value,0)).toBeLessThanOrEqual(rule.waitSeconds*1000);
 expect(stubborn.sleeps.length).toBeGreaterThan(0);
});
