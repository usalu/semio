/** 🧱 Verifies native browser draft branch exports with an independent IFC reader. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import expected from "./ifc-draft-concurrent-tabs.json";

const scratch=resolve(import.meta.dirname,"🗑️generated");
const webRoot=resolve(scratch,"web-ifc-proof");
const web=createRequire(resolve(webRoot,"package.json"))(resolve(webRoot,"web-ifc-api-node.js"));
const api=new web.IfcAPI();
const code=Number(expected.entity);
await api.Init();
const documents=await Promise.all(["original","en","de"].map(name=>readFile(resolve(scratch,"draft-tabs-"+name+".ifc"))));
const models=documents.map(bytes=>api.OpenModel(bytes));
try{
  const baseline=models[0], records=api.GetAllLines(baseline);
  assert.equal(api.GetLine(baseline,code).Name.value,expected.initialName);
  for(const [index,name] of [[1,expected.English],[2,expected.German]] as const){
    const changed=models[index];
    assert.equal(api.GetModelSchema(changed),api.GetModelSchema(baseline));
    assert.equal(api.GetLine(changed,code).Name.value,name);
    assert.equal(api.GetAllLines(changed).size(),records.size());
    for(let i=0;i<records.size();i++){
      const id=records.get(i),before=api.GetRawLineData(baseline,id);
      if(id===code)before.arguments[2].value=name;
      assert.deepEqual(api.GetRawLineData(changed,id),before);
    }
  }
  console.log(JSON.stringify({records:records.size(),unchanged:records.size()-1,entity:code,hashes:documents.map(bytes=>createHash("sha256").update(bytes).digest("hex"))}));
}finally{models.forEach(model=>api.CloseModel(model));api.Dispose()}
