/** 🎯️ Contract: a role restarts by the rule of its own code, and by the (here longer, in a test rig) foreign wait when nothing but a library of its closure changed; in the declared policy every role, the cache too, gives libraries the same rule as its own code, and every role declares what its own code is. */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {createSidecarRestartV1,sidecarRestartPolicyForV1,sidecarRestartPolicyV1,sidecarRestartScopeV1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,name:string,text:string)=>{const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);return path;};
const SECOND=1000,own={quietMilliseconds:90_000,maximumDeferralMilliseconds:600_000,graceMilliseconds:300_000,serveDeferralMilliseconds:3_600_000,minimumIntervalMilliseconds:0},foreign={quietMilliseconds:1_800_000,maximumDeferralMilliseconds:7_200_000,minimumIntervalMilliseconds:0};
const world=()=>{
 const root=mkdtempSync(join(tmpdir(),"sidecar-scope-"));scratch.push(root);
 write(root,"main.ts",'import {a} from "./own/a.ts";\nimport {b} from "./lib/b.ts";\nexport const run=a+b;\n');
 const mine=write(root,"own/a.ts","export const a=1;\n"),library=write(root,"lib/b.ts","export const b=1;\n");
 const watch=createSidecarClosureWatchV1([join(root,"main.ts")],[],root,undefined,{own:path=>path.includes("/own/")||path.endsWith("main.ts")});
 let clock=1_000_000;const events:number[]=[],lines:string[]=[],start=clock;
 const restart=createSidecarRestartV1({role:"cache",watch,policy:{...own,foreign},begin:()=>events.push(clock-start),drain:()=>{},abort:()=>{},write:line=>lines.push(line),now:()=>clock,after:(_ms,run)=>{run();}});
 return {mine,library,watch,events,lines,advance:(ms:number)=>{clock+=ms;restart.tick();},at:()=>clock-start};
};

test("the closure digest of the own files moves only for an edit of an own file; the whole digest moves for both",()=>{
 const rig=world(),base={all:rig.watch.baseline,own:rig.watch.ownBaseline};
 expect(rig.watch.closure()).toMatchObject({digest:base.all,ownDigest:base.own});
 appendFileSync(rig.library,"// x\n");
 const library=rig.watch.closure();expect(library.digest).not.toBe(base.all);expect(library.ownDigest).toBe(base.own);
 appendFileSync(rig.mine,"// y\n");
 const mine=rig.watch.closure();expect(mine.ownDigest).not.toBe(base.own);
});

const timeline:readonly Readonly<{name:string;steps:readonly Readonly<{at:number;edit?:"own"|"library"|"revert-own"}>[];until:number;restartsAt:readonly [number,number]|null}>[]=[
 {name:"a library edit alone waits for the foreign quiet period",steps:[{at:0,edit:"library"}],until:4000,restartsAt:[1800,1860]},
 {name:"a library edited without a pause restarts at the foreign maximum",steps:Array.from({length:150},(_,index)=>({at:index*60,edit:"library" as const})),until:9000,restartsAt:[7200,7260]},
 {name:"an own edit after a library edit restarts by the own rule",steps:[{at:0,edit:"library"},{at:100,edit:"own"}],until:4000,restartsAt:[190,250]},
 {name:"a reverted own edit leaves the pending library edit to the foreign rule",steps:[{at:0,edit:"library"},{at:60,edit:"own"},{at:90,edit:"revert-own"}],until:4000,restartsAt:[1800,1860]},
 {name:"nothing edited, nothing restarts",steps:[],until:4000,restartsAt:null},
];
for(const row of timeline)test(row.name,()=>{
 const rig=world();let at=0,count=0;
 for(const step of row.steps){
  while(at<step.at){rig.advance(30*SECOND);at+=30;}
  if(step.edit==="library")appendFileSync(rig.library,`// ${count++}\n`);
  if(step.edit==="own")appendFileSync(rig.mine,"// own\n");
  if(step.edit==="revert-own")writeFileSync(rig.mine,"export const a=1;\n");
 }
 while(at<row.until&&rig.events.length===0){rig.advance(30*SECOND);at+=30;}
 if(row.restartsAt===null){expect(rig.events).toEqual([]);return;}
 expect(rig.events.length).toBe(1);
 const seconds=rig.events[0]!/1000;expect(seconds).toBeGreaterThanOrEqual(row.restartsAt[0]);expect(seconds).toBeLessThanOrEqual(row.restartsAt[1]);
});

test("every role, the cache too, restarts for its whole closure by its own 15 minute rule, and the cache hands over within a bound that leaves room to read its index but not to wait an hour for a retry",()=>{
 for(const role of ["agent","scheduler","cache","graph","pool","ready","spool"]){
  const scope=sidecarRestartScopeV1(role),policy=sidecarRestartPolicyForV1(role);
  expect(scope.own.length,role).toBeGreaterThan(0);
  expect(policy.maximumDeferralMilliseconds+policy.graceMilliseconds,role).toBeLessThanOrEqual(sidecarRestartPolicyV1.reloadWithinMilliseconds);
  expect(scope.foreign,role).toEqual({quietMilliseconds:policy.quietMilliseconds,maximumDeferralMilliseconds:policy.maximumDeferralMilliseconds,minimumIntervalMilliseconds:policy.minimumIntervalMilliseconds});
 }
 const cache=sidecarRestartScopeV1("cache"),own=sidecarRestartPolicyForV1("cache");
 expect(cache.own).toEqual(["/🌐️remote-cache/","/🗄️cas/","/🛰️sidecar/"]);
 expect(own.handoverMilliseconds).toBe(600_000);
 expect(own.handoverRetryAfterMilliseconds).toBe(120_000);
 expect(own.handoverMilliseconds!+own.handoverRetryAfterMilliseconds!,"a failed hand-over is tried again well inside the 15 minute reload rule").toBeLessThanOrEqual(sidecarRestartPolicyV1.reloadWithinMilliseconds);
 expect(sidecarRestartPolicyV1.shutdownMilliseconds,"a stop ends in declared seconds").toBeLessThanOrEqual(60_000);
});
