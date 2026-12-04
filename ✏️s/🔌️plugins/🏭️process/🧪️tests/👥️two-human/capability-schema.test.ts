import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import fixture from "./capability-selection.json";

test("Process history exposes installed capability references to Geometry",()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:3,items:{type:"object",required:["machine","capability","id"],properties:{machine:{type:"string"},capability:{type:"string"},id:{type:"string"}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 for(const row of fixture.cases)expect(`capability:${new TextEncoder().encode(row.machine).length}:${row.machine}${row.capability}`).toBe(row.id);
 const root=new URL("../../🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/",import.meta.url);
 for(const [path,key] of [["🧷change-step-origin/🧬️schema/🔣️.json","newOrigin"],["🌱create-step/🧬️schema/🔣️.json","step"]]){
  const doc=JSON.parse(readFileSync(new URL(path,root),"utf8"));const origin=key==="step"?doc.properties.step.properties.origin:doc.properties.newOrigin;
  expect(origin.properties.capabilityId["x-semio-ui"].ref).toEqual({kind:"capability",domain:"geometry"});
 }
});
