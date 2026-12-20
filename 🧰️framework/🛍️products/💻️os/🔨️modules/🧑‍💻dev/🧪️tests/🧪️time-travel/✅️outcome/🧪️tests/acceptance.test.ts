import {expect,test} from "bun:test";
import Ajv from "ajv";
import {timeTravelAcceptanceStatusV1} from "../🟦️.ts";
import cases from "./🔣️.json";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {timeTravelStepPlanV1} from "../../🧭️steps/🟦️.ts";
import steps from "./🧭️steps.json";

test("the authored time-travel acceptance cases match the JSON Schema oracle",()=>{
 const oracle=new Ajv({strict:true}).compile({type:"object",required:["verdicts","failed","uncaught","hard","cancelled","invalidatedBy"],properties:{verdicts:{type:"integer",minimum:1},failed:{const:0},uncaught:{const:0},hard:{const:0},cancelled:{const:false},invalidatedBy:{type:"null"}}});
 for(const row of cases){expect(oracle(row.run)).toBe(row.expected==="pass");expect(timeTravelAcceptanceStatusV1(row.run)).toBe(row.expected);}
});

test("the actual probe returns the invalidation evidence to acceptance",()=>{
 const source=readFileSync(new URL("../../🎪️run/🟦️.ts",import.meta.url),"utf8");
 expect(source).toMatch(/return\s*\{\s*verdicts:\s*verdicts\.length,[^\n]*\binvalidatedBy\b/u);
});

test("shared journey numbers avoid the authored scenario through a SQLite oracle",()=>{
 using db=new Database(":memory:");
 for(const row of steps){
  const plan=timeTravelStepPlanV1(row.order),used=[...row.order];
  const free=(preferred:number)=>{const result=db.query("with recursive n(x) as (select 25 union all select x+1 from n where x<10000) select case when not exists(select 1 from json_each(?1) where value=?2) then ?2 else (select min(x) from n where not exists(select 1 from json_each(?1) where value=x)) end as value").get(JSON.stringify(used),preferred) as {value:number};used.push(result.value);return result.value;};
  const expected=[...row.order.map(number=>({number,kind:"scenario"})),{number:free(24),kind:"universal"},{number:free(9),kind:"console"}];
  expect(plan).toEqual(expected);expect(plan).toEqual(row.expected);
 }
});
