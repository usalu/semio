import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {register} from "./ifc-unset-source-overlay.ts";
import {text as fixture} from "./ifc-logical-fixture.ts";
import {validateScalar} from "./ifc-scalar-source-validation-fixture.ts";
register();
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {parseIfc4x3Step}=await import(root+"/🚪️io/step.ts"),{IfcEditHistory}=await import(root+"/🧬️schema/🧬️mutations/🟦️.ts"),{planIfc4x3SourceHistory,inspectIfc4x3Source,spliceIfc4x3SourceBlob}=await import(root+"/🧪️prototype/source-edits.ts");
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");assert.equal((await Bun.file(resolve(pkg,"package.json")).json()).version,"0.0.81");const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
const h=await IfcEditHistory.create(await parseIfc4x3Step(fixture));
async function capture(stage:string){const p=await planIfc4x3SourceHistory(h,{});assert.ok(p);const edits=await inspectIfc4x3Source(fixture,p,{},validateScalar);assert.ok(edits);const blob=await spliceIfc4x3SourceBlob(new Blob([fixture]),fixture,edits,{});assert.ok(blob);const bytes=new Uint8Array(await blob.arrayBuffer());const model=api.OpenModel(bytes);try{const property=api.GetLine(model,17),set=api.GetLine(model,18),rel=api.GetLine(model,19);console.log(JSON.stringify({stage,nominal:property.NominalValue,unit:property.Unit,members:set.HasProperties,related:rel.RelatedObjects,target:rel.RelatingPropertyDefinition}));assert.equal(property.Unit,null);assert.deepEqual(set.HasProperties.map((x:any)=>x.value),[17]);assert.deepEqual(rel.RelatedObjects.map((x:any)=>x.value),[16]);assert.equal(rel.RelatingPropertyDefinition.value,18);return property.NominalValue;}finally{api.CloseModel(model)}}
try{assert.ok(await capture("original"));await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:{kind:"unset"}},h.revision);assert.equal(await capture("unset"),null);await h.undoAsync(h.revision);assert.ok(await capture("undo"));await h.redoAsync(h.revision);assert.equal(await capture("redo"),null);await h.executeAsync({mutation:"setEntityValue",id:17n,index:2,path:[],value:{kind:"typedValue",value:{name:"IFCLABEL",items:[{kind:"string",value:"new"}]}}},h.revision);const retyped=await capture("retyped");assert.equal(retyped.name,"IFCLABEL");assert.equal(retyped.value,"new");}finally{api.Dispose()}
