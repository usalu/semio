/** 🎯️ Contract: a role restarts by the rule of its own code, and by the (here longer, in a test rig) foreign wait when nothing but a library of its closure changed; in the declared policy every role but the cache gives libraries the same rule as its own code, the cache server waits a day for a library and restarts at once (by its own rule) only for its own code, and every role declares what its own code is. */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {createSidecarRestartV1,remoteExecutionSidecarWatchV1,sidecarOwnPathV1,sidecarRestartPolicyForV1,sidecarRestartPolicyV1,sidecarRestartScopeV1} from "../../🟦️.ts";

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

test("every role but the cache, the agent and the scheduler restarts for its whole closure by its own 15 minute rule, and the cache hands over within a bound that leaves room to read its index but not to wait an hour for a retry",()=>{
 for(const role of ["graph","pool","ready","spool"]){
  const scope=sidecarRestartScopeV1(role),policy=sidecarRestartPolicyForV1(role);
  expect(scope.own.length,role).toBeGreaterThan(0);
  expect(policy.maximumDeferralMilliseconds+policy.graceMilliseconds,role).toBeLessThanOrEqual(sidecarRestartPolicyV1.reloadWithinMilliseconds);
  expect(scope.foreign,role).toEqual({quietMilliseconds:policy.quietMilliseconds,maximumDeferralMilliseconds:policy.maximumDeferralMilliseconds,minimumIntervalMilliseconds:policy.minimumIntervalMilliseconds});
 }
 const cache=sidecarRestartScopeV1("cache"),own=sidecarRestartPolicyForV1("cache");
 expect(own.maximumDeferralMilliseconds+own.graceMilliseconds).toBeLessThanOrEqual(sidecarRestartPolicyV1.reloadWithinMilliseconds);
 expect(cache.foreign).toEqual({quietMilliseconds:21_600_000,maximumDeferralMilliseconds:86_400_000,minimumIntervalMilliseconds:21_600_000});
 expect(own.handoverMilliseconds).toBe(600_000);
 expect(own.handoverRetryAfterMilliseconds).toBe(120_000);
 expect(own.handoverMilliseconds!+own.handoverRetryAfterMilliseconds!,"a failed hand-over is tried again well inside the 15 minute reload rule").toBeLessThanOrEqual(sidecarRestartPolicyV1.reloadWithinMilliseconds);
 expect(sidecarRestartPolicyV1.shutdownMilliseconds,"a stop ends in declared seconds").toBeLessThanOrEqual(60_000);
 const health=sidecarRestartScopeV1("health");
 expect(health.own,"the compile health schedule restarts by its own rule only for its own code").toEqual(["/🏥️compile-health/","/🛰️sidecar/🏥️health/","/🛰️sidecar/🟦️.ts"]);
 expect(health.foreign,"an hour-long compile round is not cut by every landing in the libraries it imports").toEqual({quietMilliseconds:21_600_000,maximumDeferralMilliseconds:86_400_000,minimumIntervalMilliseconds:21_600_000});
});

const root="/build/",edits:readonly Readonly<{path:string;own:boolean}>[]=[
 {path:"🌐️remote-cache/🖥️server/🟦️.ts",own:true},{path:"🌐️remote-cache/💾️store/🟦️.ts",own:true},{path:"🗄️cas/🧊️volume/🧬️schema/🔣️.json",own:true},
 {path:"🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts",own:true},{path:"🌐️remote-execution/🛰️sidecar/🟦️.ts",own:true},{path:"🌐️remote-execution/🛰️sidecar/🧰️shared/🟦️.ts",own:true},{path:"🌐️remote-execution/🛰️sidecar/🧮️closure/🟦️.ts",own:true},
 {path:"⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json",own:true},
 {path:"🧺️fleet-collect/🟦️.ts",own:true},{path:"🧺️fleet-collect/🔌️real/🟦️.ts",own:true},{path:"🧺️fleet-collect/🧬️schema/🔣️.json",own:true},
 {path:"🧺️fleet-collect/🧪️tests/🟦️.ts",own:false},{path:"🧺️fleet-collect/⌨️command/🟦️.ts",own:false},
 {path:"🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json",own:false},{path:"🌐️remote-execution/🛰️sidecar/👷️agent/🟦️.ts",own:false},{path:"🌐️remote-execution/🛰️sidecar/🗓️scheduler/🟦️.ts",own:false},{path:"🌐️remote-execution/🛰️sidecar/🚦️ready/💓️beat/🟦️.ts",own:false},
 {path:"🕸️graph/🕰️generations/🔌️load/🟨️.mjs",own:false},{path:"🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts",own:true},
 {path:"🌡️host-capacity/🧹️disk-recovery/🟦️.ts",own:true},{path:"🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json",own:true},
 {path:"🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts",own:false},{path:"🌡️host-capacity/🧹️disk-watermark/🟦️.ts",own:false},{path:"🚉️land/🏷️checkout/🟦️.ts",own:false},
];
for(const row of edits)test(`an edit of ${row.path} ${row.own?"restarts the cache server by its own rule":"waits for the foreign rule of a day"}`,()=>{
 expect(sidecarOwnPathV1(sidecarRestartScopeV1("cache").own,root+row.path)).toBe(row.own);
});

test("the real closure of the cache server is mostly libraries: its own digest holds the cache, store, cas and cache role only, so a landing elsewhere never moves it",()=>{
 const watch=remoteExecutionSidecarWatchV1("cache"),closure=watch.closure(),own=sidecarRestartScopeV1("cache").own;
 const paths=[...closure.files.keys()],owned=paths.filter(path=>sidecarOwnPathV1(own,path));
 expect(closure.ownDigest).not.toBe(closure.digest);
 expect(owned.length).toBeGreaterThan(0);expect(owned.length,"the libraries it imports are the larger part").toBeLessThan(paths.length*0.5);
 expect(paths.some(path=>path.includes("/🌐️remote-cache/🖥️server/")&&sidecarOwnPathV1(own,path))).toBe(true);
 for(const row of edits.filter(row=>row.own&&(row.path.startsWith("🧺️fleet-collect/")||row.path.startsWith("🌡️host-capacity/🧹️disk-recovery/")))){
  expect(owned.some(path=>path.endsWith(row.path)),row.path).toBe(true);
 }
 expect(paths.filter(path=>/[\\/]🚦️ready[\\/]/u.test(path)).every(path=>!sidecarOwnPathV1(own,path)),"the readiness role is not part of the cache").toBe(true);
});

test("the agent restarts promptly for the code that frees the disk it is asked to collect: the collection, the cache gc, the image budget and the disk recovery are its own code, not a foreign library",()=>{
 const own=sidecarRestartScopeV1("agent").own;
 for(const path of ["/x/🏗️build/🧺️fleet-collect/🖼️cache-images/🟦️.ts","/x/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts","/x/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts","/x/🏗️build/🌡️host-capacity/🧹️disk-recovery/🟦️.ts","/x/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🟦️.ts"])expect(sidecarOwnPathV1(own,path),path).toBe(true);
 expect(sidecarOwnPathV1(own,"/x/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts")).toBe(false);
});

test("a stale agent restarts within half an hour for a foreign library edit, never after two hours",()=>{
 const scope=sidecarRestartScopeV1("agent");
 expect(scope.foreign).toEqual({quietMilliseconds:300_000,maximumDeferralMilliseconds:1_800_000,minimumIntervalMilliseconds:900_000});
 expect(scope.foreign!.maximumDeferralMilliseconds).toBeLessThanOrEqual(1_800_000);
});
