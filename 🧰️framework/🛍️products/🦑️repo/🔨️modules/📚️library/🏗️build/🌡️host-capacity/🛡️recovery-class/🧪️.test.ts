import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./cases.json" with {type:"json"};
import {recoveryCapacityOperationV1} from "./🟦️.ts";

test("only the authored maintenance recovery uses maintenance capacity",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  const oracle=db.query("select case when ?1 in ('maintenance','cache-reset') then 'maintenance' else null end as operation").get(row.kind) as {operation:string|null};
  expect(oracle.operation).toBe(row.operation);
  expect(recoveryCapacityOperationV1(row.kind===null?undefined:{kind:row.kind})).toBe(row.operation??undefined);
 }}finally{db.close();}
});
