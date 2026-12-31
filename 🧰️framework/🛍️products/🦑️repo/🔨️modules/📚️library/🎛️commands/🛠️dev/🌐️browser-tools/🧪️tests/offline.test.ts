import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./offline.json";
import {prepareRustTargetV1} from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts";
import {binaryenPreparationV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts";

test("offline browser prerequisites use only installed tools",async()=>{
 using db=new Database(":memory:");const oracle=db.query("select case when ?2 then 'ready' when ?1 then 'missing' else 'install' end as result");
 for(const row of rows){
  expect((oracle.get(Number(row.offline),Number(row.installed)) as {result:string}).result).toBe(row.result);
  const targetCalls:string[]=[];const target=()=>prepareRustTargetV1("wasm32-unknown-unknown",row.offline,async()=>row.installed?["wasm32-unknown-unknown"]:[],async()=>{targetCalls.push("install");});
  if(row.result==="missing")await expect(target()).rejects.toThrow("wasm32-unknown-unknown");else await target();
  expect(targetCalls).toEqual(row.result==="install"?["install"]:[]);
  const optimizer=()=>binaryenPreparationV1(row.offline,row.installed);
  if(row.result==="missing")expect(optimizer).toThrow("Binaryen");else expect(optimizer()).toBe(row.result);
 }
});
