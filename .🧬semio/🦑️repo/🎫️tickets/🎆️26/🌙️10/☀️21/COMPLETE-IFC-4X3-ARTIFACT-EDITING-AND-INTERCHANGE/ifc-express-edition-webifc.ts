import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import cases from "./ifc-express-edition-scope-cases.json";
const dir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(dir,"package.json"))(resolve(dir,"web-ifc-api-node.js"));
const original=await readFile(cases.fixture,"utf8"),source=original.replace(/ENDSEC;\s*END-ISO-10303-21;/u,cases.records.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");
const api=new web.IfcAPI();await api.Init();const model=api.OpenModel(Buffer.from(source));
try{assert.equal(api.GetModelSchema(model),"IFC2X3");for(const row of cases.cases){const value=api.GetLine(model,Number(row.id))[row.field];assert.equal(value.value,row.sourceValue);console.log(JSON.stringify({id:row.id,field:row.field,value:value.value}));}}finally{api.CloseModel(model);api.Dispose();}
