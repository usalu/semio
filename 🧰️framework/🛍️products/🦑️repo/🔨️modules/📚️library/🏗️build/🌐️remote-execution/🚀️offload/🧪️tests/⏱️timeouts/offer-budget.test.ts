import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {offloadOfferBudgetV1} from "../../📐️policy/🟦️.ts";

test("ordinary offers share one preparation budget based on recorded local cost",()=>{
 const cases=JSON.parse(readFileSync(new URL("./offer-budget.json",import.meta.url),"utf8")) as {local:number|null;required:boolean;limit:number|null}[];
 const db=new Database(":memory:");
 try{
  const oracle=db.query<{budget:number|null},[number,number|null]>("WITH input(required, cost) AS (VALUES (?, ?)) SELECT CASE WHEN required=0 AND cost IS NOT NULL THEN min(300000,max(30000,CAST(cost AS INTEGER)+(cost>CAST(cost AS INTEGER)))) END AS budget FROM input");
  for(const row of cases){
   expect(oracle.get(Number(row.required),row.local)?.budget).toBe(row.limit);
   expect(offloadOfferBudgetV1(row.local??undefined,row.required)??null).toBe(row.limit);
  }
 }finally{db.close();}
});
