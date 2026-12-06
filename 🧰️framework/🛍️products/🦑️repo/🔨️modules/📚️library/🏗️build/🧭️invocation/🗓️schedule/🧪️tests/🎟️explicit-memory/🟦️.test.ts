/** 🎟️ Explicit capacity memory is the scheduler forecast, independent of unrelated learned compile peaks. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {explicitCapacityMemoryV1,scheduledInvocationEstimateV1} from "../../🟦️.ts";
import units from "./compile-units.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
test("explicit capacity amounts are isolated from compile history",async()=>{
 const db=new Database(":memory:");
 try{const sql=db.query("select case when ?1 is null then ?2 else ?1 end as amount");for(const item of fixture){const value=explicitCapacityMemoryV1(item.args);expect(value??null).toBe(item.expected);expect((await scheduledInvocationEstimateV1(item.args,async()=>({class:"phase:compile",floorMegabytes:512,limitMegabytes:7263}))).limitMegabytes).toBe((sql.get(value??null,7263) as {amount:number}).amount);}}finally{db.close();}
});

test("unit reservations raise the scheduler floor and retain a larger measured forecast",async()=>{
 const db=new Database(":memory:");
 try{
  const maximum=db.query("select max(?1,?2) as amount");
  for(const row of units){
   const args=["capacity","run","--unit="+row.unit,...row.requested===undefined?[]:["--memory="+row.requested],"--","tool"];
   const budget=await scheduledInvocationEstimateV1(args,async()=>({class:"phase:compile",floorMegabytes:512,limitMegabytes:row.forecast}));
   expect(budget.floorMegabytes).toBe(row.floor);
   expect(budget.limitMegabytes).toBe(row.limit);
   expect(budget.limitMegabytes).toBe((maximum.get(row.floor,row.forecast) as {amount:number}).amount);
  }
 }finally{db.close();}
});
