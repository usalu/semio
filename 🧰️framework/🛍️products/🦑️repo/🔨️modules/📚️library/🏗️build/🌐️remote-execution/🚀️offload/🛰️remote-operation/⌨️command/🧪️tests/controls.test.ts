import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./controls.json" with {type:"json"};
import {splitRemoteRunControlsV1} from "../🚩️controls/🟦️.ts";

test("fleet controls preserve the literal boundary",()=>{
 using db=new Database(":memory:");
 for(const row of cases){
  const actual=splitRemoteRunControlsV1(row.args), options=actual.options.map(({control,value})=>[control,value]);
  expect(options).toEqual(row.options);expect(actual.operands).toEqual(row.operands);expect(actual.literal).toEqual(row.literal);
  expect((db.query("select json(?1)=json(?2) as matches").get(JSON.stringify(options),JSON.stringify(row.options)) as {matches:number}).matches).toBe(1);
 }
});
