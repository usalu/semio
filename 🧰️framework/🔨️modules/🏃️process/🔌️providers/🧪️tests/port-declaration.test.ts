import {expect,test} from "bun:test";
import Ajv from "ajv";
import {defineScriptProviderV1,readScriptProviderMapV1,SCRIPT_PROVIDERS_ENV} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

test("provider names follow the authored name schema independently of path syntax",()=>{
 const accepts=new Ajv({strict:false}).compile(schema.properties.providers.propertyNames);
 for(const row of fixture.names){
  expect(accepts(row.name),row.name).toBe(row.valid);
  if(row.valid)expect(defineScriptProviderV1(row.name,["ping"]).name).toBe(row.name);
  else expect(()=>defineScriptProviderV1(row.name,["ping"])).toThrow("Closed script provider port declaration required");
 }
 expect(()=>defineScriptProviderV1("valid",[])).toThrow("Closed script provider port declaration required");
});

test("designation paths retain the complete schema restrictions",()=>{
 const accepts=new Ajv({strict:false}).compile(schema);
 for(const row of fixture.designations){
  expect(accepts(row.value),row.id).toBe(row.valid);
  const read=()=>readScriptProviderMapV1({[SCRIPT_PROVIDERS_ENV]:JSON.stringify(row.value)});
  if(row.valid)expect(read().version,row.id).toBe(1);
  else expect(read,row.id).toThrow("Complete script provider designation required");
 }
});
