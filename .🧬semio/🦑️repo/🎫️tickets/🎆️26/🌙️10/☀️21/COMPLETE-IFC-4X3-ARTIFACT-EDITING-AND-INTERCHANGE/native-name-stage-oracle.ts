import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import isEqual from "lodash/isEqual.js";
const { windowActionInvocation } = await import(process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts");
const root=process.cwd();
const path=root+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-stage-cases.json";
const fixture=JSON.parse(await readFile(path,"utf8"));
const validate=new Ajv().compile({type:"object",required:["schemaVersion","action","cases"],properties:{schemaVersion:{const:1},action:{const:"editSelectedName"},cases:{type:"array",minItems:1}}});
assert(validate(fixture));
for(const row of fixture.cases){
 const admitted=/^[1-9][0-9]{0,19}$/.test(row.entityId)&&row.entityId==="16"&&row.baseName==="Demo Wall"&&Buffer.byteLength(row.name)<=1020&&
 /^[0-9a-f]{64}$/.test(row.expectedRevision)&&isEqual(row.expectedRevision,row.tokenRevision)&&isEqual(row.expectedRevision,row.renderRevision)&&row.instanceId===row.renderInstanceId&&row.window===row.renderWindow;
 assert.equal(admitted,row.accepted,row.id);
 const session={pluginId:"stdio",app:{id:"s.stdio.ifc@4x3/*#editor",windowKinds:[{id:"ifc-inspector"}],modes:[{id:"edit"}],defaultModeId:"edit"},viewState:{activeModeId:"edit",windowId:row.window}};
 const args={entityId:row.entityId,name:row.name,expectedRevision:row.expectedRevision,instanceId:row.instanceId,windowId:"spoofed"};
 const got=windowActionInvocation(session as never,{controllerId:session.app.id,action:fixture.action,args} as never,[{id:row.window,windowKindId:"ifc-inspector"}],row.window,row.tokenRevision);
 assert.equal(got.expectedDocumentRevision,row.tokenRevision,row.id);
 assert.equal(got.address.windowInstanceId,row.window,row.id);
 assert.equal(got.arguments.windowId,row.window,row.id);
 assert.equal(got.arguments.expectedRevision,row.expectedRevision,row.id);
}
console.log(fixture.cases.length+" neutral Name stage and host window cases passed");

const owner=JSON.parse(await readFile(root+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-stage-owner-cases.json","utf8"));
const { default: countBy }=await import("lodash/countBy.js");
for(const row of owner.cases){
 const observed=row.cancelAfter!==undefined?"cancelled":row.replaceAfter!==undefined?"foreign-source":row.reviseAfter!==undefined?"foreign-revision":(({0:"missing",1:"ready"})[countBy(row.records,String)[String(row.target)]??0]??"duplicate");
 assert.equal(observed,row.result,row.id);
}
console.log(owner.cases.length+" independent retained selection cases passed");

const body=JSON.parse(await readFile(root+"/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/name-stage-body-cases.json","utf8"));
const bodySchema=new Ajv().compile({type:"object",required:["schemaVersion","cases","commitKeys","displayOnly"],properties:{schemaVersion:{const:1},cases:{type:"array",minItems:2,items:{type:"object",required:["locale","title","label"]}},commitKeys:{type:"array",minItems:4,maxItems:4,uniqueItems:true},displayOnly:{const:"baseName"}}});
assert(bodySchema(body));
assert(isEqual(body.commitKeys.sort(),["entityId","expectedRevision","instanceId","name"]));
for(const row of body.cases) assert(["en","de"].includes(row.locale)&&row.title&&row.label);
console.log(body.cases.length+" localized Name body cases passed");
