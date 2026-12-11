/** 🏠️ Contract: the home image counts the growth its running builds still write, evicts idle lanes oldest first and sends the next lane to a shard when it cannot hold it; the planner equals an independent Python oracle.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import {planHomeLanesV1,type HomeLanesInputV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),schemaPath=join(here,"..","🧬️schema","🔣️.json");
const oracle=(states:readonly HomeLanesInputV1[]):unknown=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),schemaPath],{input:JSON.stringify(states),encoding:"utf8",maxBuffer:1<<28});if(run.status!==0)throw Error("Python home lane oracle failed: "+run.stderr);return JSON.parse(run.stdout);};

test("every vector validates, matches the planner and the independent Python oracle",()=>{
 for(const row of fixture.vectors)expect(validateJsonSchemaSubset({definitions:schema.definitions,$ref:"#/definitions/Vector"},row),row.name).toEqual([]);
 fixture.vectors.forEach(row=>expect<unknown>(JSON.parse(JSON.stringify(planHomeLanesV1(row.input as HomeLanesInputV1))),row.name).toEqual(row.expect));
 expect<unknown>(oracle(fixture.vectors.map(row=>row.input as HomeLanesInputV1))).toEqual(fixture.vectors.map(row=>row.expect));
});

test("300 seeded random states give the same plan from the planner and the oracle and never evict a held lane",()=>{
 let seed=20261209;const next=(limit:number)=>{seed=(seed*1103515245+12345)&0x7fffffff;return (seed>>8)%limit;},G=2**30,states:HomeLanesInputV1[]=[];
 for(let round=0;round<300;round++)states.push({homeFreeBytes:next(14)*G,needBytes:(1+next(10))*G,lanes:Array.from({length:next(8)},(_,index)=>({id:"l"+index,bytes:next(9)*G,peakBytes:next(12)*G,idle:next(2)===0,lastUsedMs:next(1000)}))});
 const answers=oracle(states) as unknown[];let evictions=0;
 states.forEach((state,index)=>{const plan=JSON.parse(JSON.stringify(planHomeLanesV1(state)));evictions+=plan.evict.length;expect<unknown>(plan).toEqual(answers[index]);for(const id of plan.evict)expect(state.lanes.find(lane=>lane.id===id)!.idle).toBe(true);});
 expect(evictions).toBeGreaterThan(50);
});
