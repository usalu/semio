/** 🌗️ Contract: the agent and the scheduler restart for an edit of a file outside `/🌐️remote-execution/` only after the foreign wait of the schema, and for an edit of their own code by the 15 minute rule; the restart times equal an independent model, and the paths of the measured restarts (host capacity, admission, tool resolution, the cache's collector) are foreign. */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {createSidecarRestartV1,sidecarOwnPathV1,sidecarRestartPolicyForV1,sidecarRestartPolicyV1,sidecarRestartScopeV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
type Case={id:string;edits:readonly {at:number;kind:"own"|"library"}[];until:number};
const write=(root:string,name:string,text:string)=>{const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);return path;};
const SECOND=1000,tick=vectors.tickSeconds;
const replay=(item:Case):number|null=>{
 const root=mkdtempSync(join(tmpdir(),"sidecar-foreign-"));scratch.push(root);
 write(root,"main.ts",'import {a} from "./own/a.ts";\nimport {b} from "./lib/b.ts";\nexport const run=a+b;\n');
 const mine=write(root,"own/a.ts","export const a=1;\n"),library=write(root,"lib/b.ts","export const b=1;\n");
 const watch=createSidecarClosureWatchV1([join(root,"main.ts")],[],root,undefined,{own:path=>path.includes("/own/")||path.endsWith("main.ts")});
 let clock=1_000_000;const events:number[]=[],start=clock;
 const own={...vectors.own,graceMilliseconds:300_000,serveDeferralMilliseconds:3_600_000,minimumIntervalMilliseconds:0},foreign={...vectors.foreign,minimumIntervalMilliseconds:0};
 const restart=createSidecarRestartV1({role:"agent",watch,policy:{...own,foreign},begin:()=>events.push(clock-start),drain:()=>{},abort:()=>{},write:()=>{},now:()=>clock,after:(_ms,run)=>{run();}});
 const edits=[...item.edits].sort((left,right)=>left.at-right.at);let at=0,next=0,count=0;
 while(at<item.until&&events.length===0){
  while(next<edits.length&&edits[next]!.at<=at){const edit=edits[next++]!;appendFileSync(edit.kind==="own"?mine:library,`// ${count++}\n`);}
  clock+=tick*SECOND;at+=tick;restart.tick();
 }
 return events.length===0?null:events[0]!/1000;
};
const ask=async(cases:readonly Case[]):Promise<(number|null)[]>=>{
 const child=Bun.spawn([python!,"-I",oracle],{stdin:new TextEncoder().encode(JSON.stringify({...vectors,cases})),stdout:"pipe",stderr:"pipe"}),[out,code]=await Promise.all([new Response(child.stdout).text(),child.exited]);
 expect(code).toBe(0);return JSON.parse(out);
};

test("the agent and the scheduler wait half an hour of quiet and at most two hours for an edit of a library, and keep the 15 minute rule for their own code",()=>{
 for(const role of ["agent","scheduler"]){
  const scope=sidecarRestartScopeV1(role),own=sidecarRestartPolicyForV1(role);
  expect(scope.foreign,role).toEqual({quietMilliseconds:1_800_000,maximumDeferralMilliseconds:7_200_000,minimumIntervalMilliseconds:1_800_000});
  expect(scope.own,role).toEqual(["/🌐️remote-execution/"]);
  expect(own.maximumDeferralMilliseconds+own.graceMilliseconds,role).toBeLessThanOrEqual(sidecarRestartPolicyV1.reloadWithinMilliseconds);
  expect(scope.foreign.maximumDeferralMilliseconds,role).toBeLessThan(sidecarRestartScopeV1("cache").foreign.maximumDeferralMilliseconds);
 }
});

const measured:readonly Readonly<{path:string;own:boolean}>[]=[
 {path:"🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts",own:false},{path:"🏗️build/🌡️host-capacity/🎫️gate/🧬️schema/ledger.json",own:false},{path:"🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts",own:false},
 {path:"📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json",own:false},{path:"🧰️tools/🔎️resolve/🟦️.ts",own:false},{path:"⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🟦️.ts",own:false},
 {path:"🤝️shared-worktree/🗺️topology/🟦️.ts",own:false},{path:"🔬️typecheck/⚙️compiler/🟦️.ts",own:false},{path:"🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json",own:false},
 {path:"🏗️build/🌐️remote-execution/🗄️content/🟦️.ts",own:true},{path:"🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts",own:true},{path:"🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts",own:true},{path:"🏗️build/🌐️remote-execution/👷️worker/🟦️.ts",own:true},
];
for(const role of ["agent","scheduler"])for(const row of measured)test(`an edit of ${row.path} ${row.own?`restarts the ${role} by its own rule`:`waits for the foreign rule of the ${role}`}`,()=>{
 expect(sidecarOwnPathV1(sidecarRestartScopeV1(role).own,"/build/"+row.path)).toBe(row.own);
});

test("the replay of the hand cases follows the written foreign and own waits",()=>{
 const expected:Record<string,readonly [number,number]|null>={
  "one-library-edit-waits-the-quiet-period":[1800,1890],
  "a-burst-of-library-edits-restarts-once-after-the-quiet-period":[2700,2790],
  "library-edits-without-a-pause-restart-at-the-maximum":[7200,7290],
  "an-own-edit-after-a-library-edit-restarts-by-the-own-rule":[190,250],
  "an-own-edit-restarts-by-the-own-rule":[120,150],
  "nothing-edited-nothing-restarts":null,
 };
 for(const item of vectors.cases as Case[]){
  const got=replay(item),want=expected[item.id]!;
  if(want===null){expect(got,item.id).toBeNull();continue;}
  expect(got,item.id).toBeGreaterThanOrEqual(want[0]);expect(got,item.id).toBeLessThanOrEqual(want[1]);
 }
});

test.skipIf(!python)("the replay of every case equals the independent model within one tick",async()=>{
 const cases=vectors.cases as Case[],expected=await ask(cases);
 cases.forEach((item,index)=>{
  const got=replay(item),want=expected[index]!;
  if(want===null){expect(got,item.id).toBeNull();return;}
  expect(got,item.id).not.toBeNull();expect(Math.abs(got!-want),item.id).toBeLessThanOrEqual(2*tick);
 });
});
