import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {strict as assert} from 'node:assert';
const {IfcAPI}=createRequire(import.meta.url)("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/web-ifc-proof");
const cases=JSON.parse(await readFile("/Users/ueli/Documents/semio/🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc/🔣️.json",'utf8')).otherEditions;
const api=new IfcAPI();await api.Init();
try{for(const row of cases){const model=api.OpenModel(await readFile(row.sample));try{assert.equal(api.GetModelSchema(model),row.schema);const record=api.GetRawLineData(model,row.productId);assert.ok(record);assert.equal(record.arguments[2].value,row.entityOriginalName);const mesh=api.GetFlatMesh(model,row.productId);assert.ok(mesh.geometries.size()>0);let indices=0;for(let i=0;i<mesh.geometries.size();i++){const geo=api.GetGeometry(model,mesh.geometries.get(i).geometryExpressID);indices+=geo.GetIndexDataSize();geo.delete();}assert.ok(indices>0);console.log(JSON.stringify({schema:row.schema,id:row.productId,type:record.type,name:record.arguments[2].value,indices}));}finally{api.CloseModel(model)}}}finally{api.Dispose()}
