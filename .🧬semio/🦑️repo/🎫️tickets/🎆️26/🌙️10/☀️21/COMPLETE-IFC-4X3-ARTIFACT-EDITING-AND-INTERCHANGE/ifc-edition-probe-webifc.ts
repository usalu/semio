import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {probeIfcEdition} from "./ifc-edition-probe.ts";
import vectors from "./ifc-edition-probe-cases.json";
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),edition=await import(pathToFileURL(resolve(proto,"edition.ts")).href);
const dir=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(dir,"package.json"))(resolve(dir,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
try{for(const name of vectors.editions){const source=edition.createBlankIfc(name,new Date("2026-01-01T00:00:00Z")).replace("HEADER;","HEADER;/*"+"x".repeat(vectors.commentBytes)+"*/"),blob=new Blob([source]);const got=await probeIfcEdition(blob,edition.detectIfcEdition,{}),model=api.OpenModel(Buffer.from(source));try{assert.equal(got,name);assert.equal(api.GetModelSchema(model),name);assert.equal(api.GetAllLines(model).size(),0);assert.equal(await blob.text(),source);console.log(JSON.stringify({edition:name,bytes:blob.size,independentSchema:api.GetModelSchema(model)}));}finally{api.CloseModel(model);}}}finally{api.Dispose();}
