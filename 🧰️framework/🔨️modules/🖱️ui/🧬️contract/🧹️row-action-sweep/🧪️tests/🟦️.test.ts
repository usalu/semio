import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import type { UiValue } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";
import cases from "./cases.json" with {type:"json"};
import { mergeSweptArgs } from "../🟦️.ts";

test.each(cases)("$id", row=>{
 const result=mergeSweptArgs(row.args as UiValue[]);
 expect(result!==undefined).toBe(row.admitted);
 expect(result??null).toEqual(row.merged);
 if(result&&typeof result==="object"&&!Array.isArray(result)&&Array.isArray(result.ids)){
  using db=new Database(":memory:");
  const joined=db.query("select json_group_array(operand.value) as ids from json_each(?1) row, json_each(row.value,'$.ids') operand").get(JSON.stringify(row.args));
  expect(joined).toEqual({ids:JSON.stringify(result.ids)});
 }
});
