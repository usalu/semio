/** ✂️ Contract: a requester whose replica publishes no live cut ends in the typed, schema-owned `no-cut` fault (en+de) that names the asked worker and the machine, and says why, instead of the bare "no worker could take the operation: no cut". A job that may wait does so for a fresh cut within its own bounded waiting time, cancellable, and says what it waits for; an old cut is never used. The waiting equals an independent Python model.
 * @see ./no-cut.py */
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {REPLICA_CUT_POLICY_V1,replicaCutPathV1} from "../../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts";
import {runFleetRunCliV1} from "../⌨️command/🟦️.ts";
import fixture from "./no-cut.json" with {type:"json"};
import {runRemoteOperationV1} from "../🔌️client/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const clocked=(waits:number[]=[])=>{let at=0;return{now:()=>at,sleep:async(milliseconds:number)=>{waits.push(milliseconds);at+=milliseconds;}};};

const run=(target:Parameters<typeof runRemoteOperationV1>[0]["target"])=>runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target,budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{...clocked(),replica:{origin:"g1-server",cut:async()=>undefined,peers:async()=>[]}} as never});

test("no live replica cut ends in the typed no-cut fault naming the worker, the machine and the reason, in English and German",async()=>{
 expect(schema.policy.faults).toContain("no-cut");
 const outcome=await run({kind:"worker",name:"g1-m07"});
 expect(outcome.kind).toBe("fault");
 if(outcome.kind!=="fault")return;
 expect(outcome.fault.code).toBe("no-cut");
 for(const text of [outcome.fault.en,outcome.fault.de]){expect(text).toContain("g1-m07");expect(text).toContain("g1-server");expect(text).toContain("cut");expect(text).not.toContain("{");}
 expect(outcome.fault.en).toMatch(/older generation.*stale or missing/u);
 expect(outcome.fault.de).toMatch(/älteren Generation.*veraltet oder fehlt/u);
 expect(outcome.fault.en).not.toBe("no worker could take the operation: no cut");
});

test("an unnamed target says any",async()=>{
 const outcome=await run({kind:"any",capability:"tools",headroomMegabytes:0});
 expect(outcome.kind==="fault"&&outcome.fault.code).toBe("no-cut");
 expect(outcome.kind==="fault"&&outcome.fault.en).toContain("for any");
});

test("a cut that is missing for a moment is waited for, at most as long as a record stays fresh",async()=>{
 for(const [missing,asks,code] of [[0,1,"worker-unknown"],[2,3,"worker-unknown"],[99,16,"no-cut"]] as const){
  let asked=0;const waits:number[]=[];
  const outcome=await runRemoteOperationV1({root:"/nonexistent",memoRoot:"/nonexistent",environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"g1-m07"},budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{...clocked(waits),fleetWorkers:async()=>({workers:[{origin:"g1-m10",properties:[]}]}),replica:{origin:"g1-server",cut:async()=>asked++<missing?undefined:{},peers:async()=>[]}} as never});
  expect(asked,String(missing)).toBe(asks);
  expect(waits.length,String(missing)).toBe(asks-1);
  expect(waits.every(wait=>wait===2000)).toBe(true);
  expect(outcome.kind==="fault"&&outcome.fault.code,String(missing)).toBe(code);
 }
});

test("a job waits for a fresh cut within its own waiting time, cancellable, as the independent model says, and says for how long no position was written",async()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./no-cut.py",import.meta.url)),fileURLToPath(new URL("./no-cut.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 expect(REPLICA_CUT_POLICY_V1.freshMilliseconds).toBe(30000);
 const expected=JSON.parse(done.stdout) as {asks:number;code:string;said:number[][];queueMilliseconds:number[]}[];
 for(const [at,row] of fixture.cases.entries()){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"no-cut-")),controller=new AbortController(),said:number[][]=[];
  let now=0,asks=0;
  const queueMilliseconds:number[]=[];
  try{
   if(row.writtenSecondsAgo!==null){mkdirSync(dirname(replicaCutPathV1(root)),{recursive:true});writeFileSync(replicaCutPathV1(root),JSON.stringify({version:1,origin:"g1-server",wallMs:-row.writtenSecondsAgo*1000,cursors:{}}));}
   const outcome=await runRemoteOperationV1({root,memoRoot:root,environment:{},id:"leases status",arguments:{},target:{kind:"worker",name:"g1-m07"},budget:{seconds:row.budgetSeconds,memoryMegabytes:512},language:"en",signal:controller.signal,onCutWait:(seconds,left)=>said.push([seconds,left]),ports:{now:()=>now,sleep:async(milliseconds:number)=>{now+=milliseconds;if(row.cancelAfterMilliseconds!==null&&now>=row.cancelAfterMilliseconds)controller.abort();},fleetWorkers:async()=>({workers:[{origin:"g1-m07",properties:[{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}]}]}),candidates:async()=>[{origin:"g1-m07"}],openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async()=>({digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}}),execute:async(input:Readonly<{queueMilliseconds?:number}>)=>{queueMilliseconds.push(input.queueMilliseconds??0);return{kind:"declined",reason:"queue-timeout",detail:"queue"};},replica:{origin:"g1-server",cut:async()=>{asks++;return row.freshAfterMilliseconds!==null&&now>=row.freshAfterMilliseconds?{}:undefined;},peers:async()=>[]}} as never});
   expect({asks,code:outcome.kind==="fault"?outcome.fault.code:"done",said,queueMilliseconds},row.name).toEqual(expected[at]!);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the waiting line names what is missing, in English and German",async()=>{
 for(const [language,line] of [["en","leases status: this machine's own replica has written no position for 0 s; waiting for one, at most 30 s more."],["de","leases status: das eigene Replikat dieser Maschine hat seit 0 s keinen Stand geschrieben; wartet darauf, noch höchstens 30 s."]] as const){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"no-cut-")),progress:string[]=[];
  let now=0;
  try{
   const ports={registry:join(root,"registry"),scratch:root,progress:(text:string)=>progress.push(text),ports:{now:()=>now,sleep:async(milliseconds:number)=>{now+=milliseconds;},candidates:async()=>[],replica:{origin:"requester",cut:async()=>undefined,peers:async()=>[]}}};
   expect(await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds=30"],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},()=>{},ports as never)).toBe(2);
   expect(progress.filter(text=>text===line),progress.join("\n")).toHaveLength(1);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
