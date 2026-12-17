import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./hub-host-pressure-cases.json";
import {eligibleHostPressureV1} from "./hub-host-pressure-policy.ts";

test("the hard threshold and exact custody decide the guarded operation",()=>{
 const db=new Database(":memory:");
 const sql=db.query("select (? = 1 and ? = 1 and ? < ?) as eligible");
 for(const row of cases){
  expect(eligibleHostPressureV1(row.expected,row.enabled,row.free,row.hard)).toBe(row.eligible);
  expect(Boolean((sql.get(Number(row.expected),Number(row.enabled),row.free,row.hard) as {eligible:number}).eligible)).toBe(row.eligible);
 }
 db.close();
});
