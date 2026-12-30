/** 🧪️ Idle directory collection plans dependencies without retiring in a dry run. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {runIdleCacheCollectionV1} from "../🟦️.ts";
import cases from "./🔣️idle-run.json" with {type:"json"};

test("idle directory collection follows the independent SQLite plan",async()=>{
 using oracle=new Database(":memory:");
 for(const row of cases){
  const expected=oracle.query("select 'dependencies:' || case ?1 when 1 then 'plan' else 'collect' end as action where ?2 is null or exists(select 1 from json_each(?2) where value='dependencies') union all select 'stage-trash:' || case ?1 when 1 then 'plan' else 'collect' end where ?2 is null or exists(select 1 from json_each(?2) where value='source-snapshots') union all select 'runs:' || case ?1 when 1 then 'plan' else 'pack' end where ?2 is null or exists(select 1 from json_each(?2) where value='run-records') union all select 'retire' where ?1=0 and ?2 is null").all(Number(row.dryRun),row.selected===undefined?null:JSON.stringify(row.selected)).map((item:any)=>item.action);
  expect(expected).toEqual(row.actions);
  const actions:string[]=[];
  await runIdleCacheCollectionV1(row.dryRun,{collectDependencies:async plan=>{actions.push(plan?"dependencies:plan":"dependencies:collect");},collectStageTrash:async plan=>{actions.push(plan?"stage-trash:plan":"stage-trash:collect");},packRuns:async plan=>{actions.push(plan?"runs:plan":"runs:pack");},retire:async()=>{actions.push("retire");}},row.selected);
  expect(actions).toEqual(expected);
 }
});
