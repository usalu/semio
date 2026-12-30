import { expect,jest,test } from "bun:test";
import { Database } from "bun:sqlite";
import { BUSY_SIGN_CONTRACT_V1,createBusySignV1 } from "../🟦️.ts";
import cases from "./cases.json" with {type:"json"};
test.each(cases)("$id", row=>{
 jest.useFakeTimers();
 try{
  let last:(()=>void)|undefined;
  const changes:boolean[]=[],active:(()=>void)[]=[];
  const sign=createBusySignV1();
  sign.subscribe(()=>{if(sign.shown()!==(changes.at(-1)??false))changes.push(sign.shown());});
  for(const operation of row.ops){
   if(operation==="begin")active.push(sign.begin());
   if(operation==="end"){last=active.shift();last?.();}
   if(operation==="same-end")last?.();
   if(operation==="tick")jest.advanceTimersByTime(BUSY_SIGN_CONTRACT_V1.afterMs);
  }
  expect(changes).toEqual(row.expected);
  using db=new Database(":memory:");
  expect(db.query(`select total(case when value=1 then 1 else -1 end) as active from json_each(?1)`).get(JSON.stringify(changes))).toEqual({active:0});
 }finally{jest.useRealTimers();}
});
