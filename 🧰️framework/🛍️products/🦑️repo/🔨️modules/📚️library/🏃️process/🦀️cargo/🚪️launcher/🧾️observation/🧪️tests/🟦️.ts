import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {launchRepositoryCargoV1} from "../../🟦️.ts";
import {createCargoInvocationObservationV1,publishCargoInvocationObservationV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
test("compiler event observations match independent neutral vectors",()=>{
 const oracle=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as Record<string,{valid:boolean;units:number;buildScripts:number}>;
 for(const item of fixture.cases){
  const observer=createCargoInvocationObservationV1();
  for(const event of item.lines)observer.line(JSON.stringify(event),"stdout");
  if(!expected[item.id]!.valid){expect(()=>observer.finish(item.status),item.id).toThrow();continue;}
  const result=observer.finish(item.status);
  expect(result.units.length,item.id).toBe(expected[item.id]!.units);
  expect(result.buildScripts.length,item.id).toBe(expected[item.id]!.buildScripts);
  expect(expected[item.id]!.valid,item.id).toBe(item.valid);
 }
});
test("diagnostics cannot manufacture compiler observations",()=>{
 const observer=createCargoInvocationObservationV1();
 observer.line(JSON.stringify({reason:"compiler-artifact"}),"stderr");
 observer.line(JSON.stringify({reason:"build-finished",success:true}),"stderr");
 expect(()=>observer.finish(0)).toThrow();
});

test("observation count schema agrees with a third-party JSON Schema validator",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Outcome"});
 expect(validate({version:1,units:1,buildScripts:0})).toBe(true);
 expect(validate({version:1,units:0,buildScripts:0})).toBe(false);
});

test("the managed Cargo launcher exposes the observation owner",()=>{expect(typeof launchRepositoryCargoV1).toBe("function");});

test("the exact owned receipt is consumed only after a successful complete invocation",async()=>{
 const events:string[]=[],make=(complete:boolean)=>{const observer=createCargoInvocationObservationV1();observer.line(JSON.stringify({reason:"compiler-artifact"}),"stdout");if(complete)observer.line(JSON.stringify({reason:"build-finished",success:true}),"stdout");return observer;};
 const write=async(rows:ReturnType<ReturnType<typeof createCargoInvocationObservationV1>["finish"]>)=>{events.push("write:"+rows.units.length);return "owned/exact.json";},consume=async(path:string)=>{events.push("consume:"+path);};
 await expect(publishCargoInvocationObservationV1(make(false),0,write,consume)).rejects.toThrow();expect(events).toEqual([]);
 await publishCargoInvocationObservationV1(make(true),0,write,consume);expect(events).toEqual(["write:1","consume:owned/exact.json"]);
 await expect(publishCargoInvocationObservationV1(make(true),0,async()=>{throw Error("refused");},consume)).rejects.toThrow();expect(events).toHaveLength(2);
});

test("oversized and malformed compiler streams are refused",()=>{
 for(const line of ["{"+"x".repeat(1048576),"{not-json"]){const observer=createCargoInvocationObservationV1();observer.line(line,"stdout");observer.line(JSON.stringify({reason:"compiler-artifact"}),"stdout");observer.line(JSON.stringify({reason:"build-finished",success:true}),"stdout");expect(()=>observer.finish(0)).toThrow();}
});
