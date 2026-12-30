import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import c from "./ifc-material-direct-type-cases.json";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official"),bytes=new Uint8Array(await Bun.file(resolve(root,c.fixture)).arrayBuffer()),model=api.OpenModel(bytes);
try{const type=api.GetLine(model,c.type),relation=api.GetLine(model,c.relation),typeRel=api.GetLine(model,c.typeRelation),direct=api.GetLine(model,c.occurrenceRelation);assert.equal(type.type,web.IFCCOLUMNTYPE);assert.deepEqual(relation.RelatedObjects.map((x:any)=>x.value),[c.type]);assert.equal(relation.RelatingMaterial.value,c.material);assert.deepEqual(typeRel.RelatedObjects.map((x:any)=>x.value),[c.occurrence]);assert.equal(typeRel.RelatingType.value,c.type);assert.deepEqual(direct.RelatedObjects.map((x:any)=>x.value),[c.occurrence]);assert.equal(direct.RelatingMaterial.value,c.occurrenceMaterial);console.log(JSON.stringify({fixture:c.fixture,sha256:createHash("sha256").update(bytes).digest("hex"),...c}));}finally{api.CloseModel(model);api.Dispose()}
