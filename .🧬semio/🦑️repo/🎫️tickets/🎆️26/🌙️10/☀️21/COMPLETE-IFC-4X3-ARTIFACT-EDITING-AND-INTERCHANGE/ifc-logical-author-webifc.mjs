/** 🔬 Independently reads the browser-authored IFC nominal values with WebIFC. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";

const {valid}=JSON.parse(await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/property-logical-cases.json"),"utf8"));
const web=createRequire(import.meta.url)(join(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const api=new web.IfcAPI();
await api.Init();
const bytes=await readFile(process.argv[2]);
const model=api.OpenModel(bytes);
try{
  const relationIds=api.GetLineIDsWithType(model,web.IFCRELDEFINESBYPROPERTIES);
  assert.equal(relationIds.size(),1);
  const relation=api.GetLine(model,relationIds.get(0));
  assert.deepEqual(relation.RelatedObjects.map(entry=>entry.value),[16]);
  const set=api.GetLine(model,relation.RelatingPropertyDefinition.value);
  assert.equal(set.Name.value,"DecisionLog");
  const values=set.HasProperties.map(({value})=>api.GetLine(model,value));
  assert.equal(values.length,3);
  assert.deepEqual(values.map(row=>[row.Name.value,row.NominalValue.name,row.NominalValue.value??null]),
    valid.map(row=>["Decision "+row.value,"IFCLOGICAL",row.effective]));
  console.log(JSON.stringify({model,set:set.Name.value,values:values.map(row=>row.NominalValue.value??null),bytes:bytes.length}));
}finally{api.CloseModel(model);api.Dispose();}
