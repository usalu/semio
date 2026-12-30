import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const schema=JSON.parse(readFileSync(base+"🏃️execution/🧬️schema/🌐️remote-execution.json","utf8"));
const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts"));
const Ajv=createRequire(resolve("package.json"))("ajv");
const cases=JSON.parse(readFileSync(new URL("./fleet-refusal-diagnostic-cases.json",import.meta.url),"utf8"));
const pointers={
 machine:"#/definitions/LoadRow/properties/refusals/items/properties/cause",
 aggregate:"#/definitions/FleetLoad/properties/refusals/items/properties/cause",
 admission:"#/definitions/Refusal",
 task:"#/definitions/TaskResult/properties/refusal",
 cooldown:"#/definitions/LoadRow/properties/claim/properties/cooldowns/items/properties/cause",
};
test("mounted observed count contract accepts only declared diagnostic causes",()=>{
 for(const item of cases){
  const sub={$ref:pointers[item.slot]};
  const oracle=new Ajv({strict:false}).compile({...schema,...sub});
  expect(oracle(item.cause),item.name+" AJV").toBe(item.accepted);
  expect(validateJsonSchemaSubset(sub,item.cause,schema).length===0,item.name+" repository").toBe(item.accepted);
 }
});
test("mounted type separates observation and worker admission",()=>{
 const core=readFileSync(base+"🌐️remote-execution/🟦️.ts","utf8"),status=readFileSync(base+"🌐️remote-execution/🚢️status/🟦️.ts","utf8");
 expect(core).toContain('export type RemoteExecutionFleetObservedRefusalV1=RemoteExecutionRefusalV1|"attaches"|"implementation-behind";');
 expect(core.match(/export type RemoteExecutionRefusalV1=[^;]+;/)?.[0]).not.toContain("implementation-behind");
 expect(status.match(/cause:RemoteExecutionFleetObservedRefusalV1/g)?.length).toBe(2);
 expect(schema.definitions.LoadRow.properties.claim.properties.cooldowns.items.properties.cause.$ref).toBe("#/definitions/Refusal");
});
