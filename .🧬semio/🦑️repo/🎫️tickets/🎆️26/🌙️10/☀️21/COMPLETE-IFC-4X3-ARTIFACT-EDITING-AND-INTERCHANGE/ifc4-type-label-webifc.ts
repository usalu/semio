/** 🪟 Independently validate the authentic edited type and its assigned occurrences. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),path=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc"),original=await Bun.file(path).text(),bytes=new Uint8Array(await Bun.file(resolve(import.meta.dirname,"🗑️generated/ifc4-type-label-browser.ifc")).arrayBuffer());
assert.equal(new TextDecoder().decode(bytes),original.replace("IFCLABEL('W-120')","IFCLABEL('W-121')"));assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");
const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const m=api.OpenModel(bytes);
try{const type=api.GetLine(m,169),set=api.GetLine(m,168),value=api.GetLine(m,166),relation=api.GetLine(m,901);assert.ok(type.HasPropertySets.some((v:any)=>v.value===168));assert.ok(set.HasProperties.some((v:any)=>v.value===166));assert.equal(value.NominalValue.value,"W-121");assert.equal(relation.RelatingType.value,169);assert.deepEqual(relation.RelatedObjects.map((v:any)=>v.value),[437,467,488]);console.log(JSON.stringify({version:"0.0.81",type:169,set:168,property:166,value:"W-121",occurrences:3,sha256:createHash("sha256").update(bytes).digest("hex")}))}finally{api.CloseModel(m);api.Dispose()}
