import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {stage,stageTypes} from "./fleet-refusal-diagnostic-anchors.mjs";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧬️schema/🌐️remote-execution.json";
const validator=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/🟦️.ts"));
const current=readFileSync(path,"utf8");
function baseline(text){
 const block='    "FleetObservedRefusal": {\n      "description": "A diagnostic refusal cause observed in fleet load counts, without changing worker admission.",\n      "anyOf": [{"$ref": "#/definitions/Refusal"}, {"const": "implementation-behind"}]\n    },\n';
 if(!text.includes(block))return text;
 if(text.split(block).length!==2||text.split('#/definitions/FleetObservedRefusal').length!==3)throw Error("Mounted schema anchors changed");
 return text.replace(block,"").replaceAll('#/definitions/FleetObservedRefusal','#/definitions/Refusal');
}
const original=baseline(current),schema=JSON.parse(original),updated=JSON.parse(stage(original));

const Ajv=createRequire(resolve("package.json"))("ajv");
const cases=JSON.parse(readFileSync(new URL("./fleet-refusal-diagnostic-cases.json",import.meta.url),"utf8"));
const pointers={
 machine:"#/definitions/LoadRow/properties/refusals/items/properties/cause",
 aggregate:"#/definitions/FleetLoad/properties/refusals/items/properties/cause",
 admission:"#/definitions/Refusal",
 task:"#/definitions/TaskResult/properties/refusal",
 cooldown:"#/definitions/LoadRow/properties/claim/properties/cooldowns/items/properties/cause",
};
test("shared cases agree with AJV and the repository schema validator",()=>{
 for(const item of cases){
  const root=updated,sub={$ref:pointers[item.slot]};
  const oracle=new Ajv({strict:false}).compile({...root,...sub});
  expect(oracle(item.cause),item.name+" AJV").toBe(item.accepted);
  expect(validator.validateJsonSchemaSubset(sub,item.cause,root).length===0,item.name+" repository").toBe(item.accepted);
 }
});
test("only the two observation refs change and admission definitions remain byte-equivalent",()=>{
 expect(updated.definitions.Refusal).toEqual(schema.definitions.Refusal);
 expect(updated.definitions.TaskResult).toEqual(schema.definitions.TaskResult);
 expect(updated.definitions.LoadRow.properties.claim).toEqual(schema.definitions.LoadRow.properties.claim);
 expect(updated.definitions.FleetObservedRefusal.anyOf).toEqual([{$ref:"#/definitions/Refusal"},{const:"implementation-behind"}]);
});
test("missing and repeated anchors refuse the staged change",()=>{
 const text=original;
 expect(()=>stage(text.replace('"Refusal": {','"Renamed": {'))).toThrow();
 expect(()=>stage(stage(text))).toThrow();
});

test("observation types widen without changing the worker result type",()=>{
 const core=readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🟦️.ts","utf8");
 const status=readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts","utf8");
 const typeLine='\n\n/** 📊️ Refusal causes reported by fleet-load diagnostic counters. */\nexport type RemoteExecutionFleetObservedRefusalV1=RemoteExecutionRefusalV1|"attaches"|"implementation-behind";';
 const originalCore=core.replace(typeLine,"");
 const originalStatus=status.replace('type RemoteExecutionDemandReportV1,type RemoteExecutionFleetObservedRefusalV1} from "../🟦️.ts";','type RemoteExecutionDemandReportV1} from "../🟦️.ts";').replaceAll("cause:RemoteExecutionFleetObservedRefusalV1;count:number","cause:string;count:number");
 const changed=stageTypes(originalCore,originalStatus);
 expect(changed.core).toContain('export type RemoteExecutionFleetObservedRefusalV1=RemoteExecutionRefusalV1|"attaches"|"implementation-behind";');
 expect(changed.core.match(/export type RemoteExecutionRefusalV1=[^;]+;/)?.[0]).toBe(core.match(/export type RemoteExecutionRefusalV1=[^;]+;/)?.[0]);
 expect(changed.status.match(/cause:RemoteExecutionFleetObservedRefusalV1/g)?.length).toBe(2);
 expect(()=>stageTypes(changed.core,changed.status)).toThrow();
});
