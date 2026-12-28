/** 🎫️ Contract: every predicate of every stage, stated or not, makes a free job wait, try the next worker or end as an independent Python model says; the reason survives the wire unchanged and matches its schema; the queued wait can be cancelled and runs out.
 * @see ./🔣️.json, ./🐍️.py, ../../🩺️failure/🧬️schema/🔣️.json */
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {expect,test} from "bun:test";
import failureSchema from "../../🩺️failure/🧬️schema/🔣️.json" with {type:"json"};
import policySchema from "../../🛰️remote-operation/🧬️schema/🔣️.json" with {type:"json"};
import {offloadRefusalOfStatusV1,schedulingRefusalDetailV1,type SchedulingRefusalV1} from "../../🩺️failure/🟦️.ts";
import {readOffloadReasonCountersV1} from "../../📊️counters/🟦️.ts";
import {runFleetRunCliV1} from "../../🛰️remote-operation/⌨️command/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const path=(relative:string)=>fileURLToPath(new URL(relative,import.meta.url));
const model=()=>{
 const done=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../../🩺️failure/🧬️schema/🔣️.json"),path("../../🛰️remote-operation/🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 return JSON.parse(done.stdout) as {closed:boolean;waits:boolean[]};
};
const cases=fixture.stages.flatMap(stage=>fixture.predicates.flatMap(predicate=>fixture.stated.flatMap(stated=>fixture.partners.map(partner=>({stage:stage as SchedulingRefusalV1["stage"],predicate,stated,partner})))));
const stated=(stage:SchedulingRefusalV1["stage"],predicate:string,worker:string):SchedulingRefusalV1=>({stage,predicate,momentary:predicate==="open"||(policySchema.policy.waiting[stage] as readonly string[]).includes(predicate),worker});

async function run(refusals:readonly (SchedulingRefusalV1|undefined)[],queued:"queue-timeout"|"cancel"){
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"refusal-case-")),written:string[]=[],progress:string[]=[],controller=new AbortController();
 let asked=0,pinned=true,unpinned=0;
 try{
  const ports={registry:join(root,"registry"),scratch:root,signal:controller.signal,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>refusals.map((_,at)=>({origin:"g1-w"+at})),openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{pinned=JSON.stringify(input).includes("semio-pin");return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>{
   if(pinned){const refusal=refusals[asked++];return{kind:"declined",reason:"no-idle-machine",detail:"No compatible worker can accept this action",...refusal===undefined?{}:{refusal}};}
   unpinned++;
   if(queued==="cancel"){controller.abort();return{kind:"declined",reason:"cancelled",detail:""};}
   return{kind:"declined",reason:"queue-timeout",detail:"queue"};
  }}};
  const code=await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},(line:string)=>written.push(line),ports as never);
  return{code,asked,unpinned,progress,result:JSON.parse(written.at(-1)!),unstated:readOffloadReasonCountersV1(root)["reason-not-stated"]??0};
 }finally{rmSync(root,{recursive:true,force:true});}
}

test("a stated reason survives the wire unchanged and matches its schema; another detail or a value outside the schema states none",()=>{
 const validate=new Ajv().compile(failureSchema.definitions.SchedulingRefusal);
 for(const stage of fixture.stages as SchedulingRefusalV1["stage"][])for(const predicate of fixture.predicates){
  const refusal={...stated(stage,predicate,"g1-w0"),measured:0,needed:512,said:"words / Worte …"};
  expect(validate(refusal),predicate).toBe(true);
  expect(offloadRefusalOfStatusV1({details:[schedulingRefusalDetailV1(refusal)]})).toEqual(refusal);
 }
 expect(offloadRefusalOfStatusV1({details:[]})).toBeUndefined();
 expect(offloadRefusalOfStatusV1({details:[schedulingRefusalDetailV1(stated("refused","secret-token","g1-w0"))]})).toBeUndefined();
});

test("every predicate and stage, stated or not, waits or ends as the independent model says, after the next worker was tried",async()=>{
 const expected=model();
 expect(expected.closed).toBe(true);
 for(const [at,row] of cases.entries()){
  const mine=row.stated?stated(row.stage,row.predicate,"g1-w0"):undefined,other=row.partner==="momentary"?{...fixture.partner,worker:"g1-w1"} as SchedulingRefusalV1:mine===undefined?undefined:{...mine,worker:"g1-w1"};
  const got=await run([mine,other],"queue-timeout"),label=JSON.stringify(row);
  expect(got.asked,label).toBe(2);
  expect(got.unpinned,label).toBe(expected.waits[at]?1:0);
  expect(got.code,label).toBe(2);
  expect(got.unstated,label).toBe([mine,other].filter(value=>value===undefined).length);
 }
},60_000);

test("the queued wait can be cancelled and runs out, and says what it waits for",async()=>{
 for(const row of fixture.queued){
  const got=await run([undefined,stated("refused","memory","g1-w1")],row.end as "queue-timeout"|"cancel");
  expect(got.result.fault.code,row.name).toBe(row.code);
  expect(got.progress.filter(line=>line.includes("waiting in the scheduler queue"))).toEqual([`leases status: no worker has room now (g1-w0 refused without stating a reason; g1-w1 refused after accepting, by memory); waiting in the scheduler queue for any compatible worker, at most ${fixture.budgetSeconds} s.`]);
 }
});
