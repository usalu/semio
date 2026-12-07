import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readCargoCompilationGraphV1} from "@semio-tech/process/artifacts/native-build/units";
import cargoFixture from "@semio-tech/process/artifacts/native-build/units/testing/fixtures.json";
import {cargoRustAdapterRefusalsV1} from "../🟦️.ts";
import fixture from "./🔣️.json";

test("selected Cargo adapter refusal follows the planned build-script edge before Source reads",()=>{
 const db=new Database(":memory:"),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};
 try{for(const row of fixture.cases){
  const {roots,units}=structuredClone(cargoFixture.cases.find(input=>input.id===row.base)!) as {roots:unknown;units:{mode:string;dependencies:{index:number}[]}[]};
  if(row.scriptRun){
   units.push({...units[2]!,mode:"run-custom-build",dependencies:[{...units[3]!.dependencies[2]!,index:2}]});
   units[3]!.dependencies[2]!.index=4;
  }
  const graph=readCargoCompilationGraphV1({version:1,roots,units},cargoFixture.metadata,"/repo");
  const expected=db.query(`WITH RECURSIVE
   units AS (SELECT value->>'id' AS id,value->>'kind' AS kind,value->>'packageName' AS package,value->>'dependencies' AS dependencies FROM json_each(?)),
   unavailable(id,adapter) AS (
    SELECT id,kind FROM units WHERE kind IN ('build-script','build-script-run','proc-macro')
    UNION SELECT id,'effective-profile' FROM units WHERE package IN (SELECT value FROM json_each(?))
   ),
   inherited(id,adapter) AS (
    SELECT id,adapter FROM unavailable
    UNION SELECT unit.id,prior.adapter FROM units unit,json_each(unit.dependencies) edge JOIN inherited prior ON edge.value->>'unit'=prior.id
   ) SELECT id,adapter FROM inherited ORDER BY id,adapter`).all(JSON.stringify(graph.units),JSON.stringify(row.unsupportedProfiles));
  const refusals=cargoRustAdapterRefusalsV1(graph,control);
  expect<unknown>(refusals.flatMap(item=>item.adapters.map(adapter=>({id:item.unit,adapter}))),row.id).toEqual(expected);
  expect([...new Set(refusals.flatMap(item=>item.adapters))].sort(),row.id).toEqual(row.adapters);
  expect(graph.units.every(unit=>!unit.sourceInputs.length),row.id).toBe(true);
 }}finally{db.close();}
});
