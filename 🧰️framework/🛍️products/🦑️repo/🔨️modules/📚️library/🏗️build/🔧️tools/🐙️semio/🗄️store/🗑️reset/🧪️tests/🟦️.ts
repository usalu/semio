import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {planSemioProductsResetV1,readSemioProductsResetPlanV1,type Row} from "../plan.ts";

test("Semio reset conserves its exact namespace census and rejects changed plans",()=>{
 const ajv=new Ajv({strict:true});
 const request=ajv.compile(schema.definitions.Request),result=ajv.compile(schema.definitions.Result);
 for(const row of fixture.cases){
  const paths=row.request.rows as Row[];
  if(row.plan){
   expect(request(row.request),row.name).toBe(true);
   const answer=planSemioProductsResetV1(paths,()=>{});
   expect(answer,row.name).toEqual(row.plan);
   expect(result({version:1,plan:answer}),row.name).toBe(true);
   expect(readSemioProductsResetPlanV1(paths,answer,()=>{}),row.name).toEqual(answer);
  }else expect(()=>planSemioProductsResetV1(paths,()=>{}),row.name).toThrow();
 }
 const rows=fixture.cases[1]!.request.rows as Row[],plan=fixture.cases[1]!.plan!;
 for(const corruption of [
  {...plan,remove:[...plan.remove.slice(0,-1),plan.remove.at(-2)]},
  {...plan,remove:[...plan.remove].reverse()},
  {...plan,permissions:[...plan.permissions].reverse()},
  {...plan,permissions:[3,4]},
  {...plan,remove:[...plan.remove,7]},
 ]){
  expect(()=>readSemioProductsResetPlanV1(rows,corruption,()=>{})).toThrow();
 }
 for(const step of [1,4,11]){
  let count=0;
  expect(()=>planSemioProductsResetV1(rows,()=>{if(++count===step)throw Error("cancelled");})).toThrow("cancelled");
 }
});
