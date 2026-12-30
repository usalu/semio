import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { guardDocumentCloseV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { resolveRuntimeKeyV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
const root=new URL("../../../../../../../",import.meta.url), source="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/";
const cases=JSON.parse(readFileSync(new URL("./pdf-close-affordance-vectors.json",import.meta.url),"utf8"));
const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["name","initial","flush","after","discard","stale","expected"],additionalProperties:false,properties:{name:{type:"string"},initial:{enum:["saved","unsaved"]},flush:{enum:["unused","flushed","failed","cancelled"]},after:{enum:["saved","unsaved"]},discard:{type:"boolean"},stale:{type:"boolean"},expected:{enum:["close","stay"]}}}}}};
assert(new Ajv({strict:true}).validate(schema,cases));
for(const row of cases.cases){
 let current=true,kind=row.initial,confirmation=0,flushes=0;
 const actual=await guardDocumentCloseV1({
   signal:new AbortController().signal,isCurrent:()=>current,
   saved:()=>kind==="saved"?{kind:"saved"}:{kind:"unsaved",pending:1,failure:null},
   flush:async()=>{flushes++;kind=row.after;if(row.stale)current=false;return row.flush;},
   confirmDiscard:async()=>{confirmation++;return row.discard},
 });
 assert.equal(actual,row.expected,row.name);
 assert.equal(flushes,row.flush==="unused"?0:1,row.name);
 if(row.stale||row.flush==="cancelled"||row.flush==="unused"||row.flush==="flushed")assert.equal(confirmation,0,row.name);
}
const entries=new Map([["one",{session:{pluginId:"pdf",instanceId:7},documentId:"a"}],["other",{session:{pluginId:"other",instanceId:7},documentId:"b"}]]);
assert.equal(resolveRuntimeKeyV1(entries,{pluginId:"pdf",instanceId:7}),"one");
assert.equal(resolveRuntimeKeyV1(entries,{pluginId:"pdf",instanceId:8}),null);
entries.set("ambiguous",{session:{pluginId:"pdf",instanceId:7},documentId:"c"});
assert.equal(resolveRuntimeKeyV1(entries,{pluginId:"pdf",instanceId:7}),null);
const config=JSON.parse(readFileSync(new URL(source+"🧭️pinned-chrome/🔣️.json",root),"utf8"));
assert(config.profiles.pinnedLocal.documentBar && !config.documentActions.some(action=>action.verb==="close"));
const text=readFileSync(new URL(source+"🗄️shell-uri-documents/🟠️close-document/🟦️.ts",root),"utf8");
const start=text.indexOf("  const closeDocument = useCallback("),end=text.indexOf("  closeDocumentRef.current = closeDocument;",start);
assert(start>=0&&end>start);
const close=text.slice(start,end);
assert(close.includes("retireDocumentAttachment(")&&close.includes("openDocumentSessionsRef.current.delete(runtimeKey)"));
assert(!/destroyApp\(|newDocument\(|SET_SESSION|refreshUi\(/.test(close));
console.log("Actual guard and runtime-key helpers match neutral cases; the pinned Close action is absent and attachment close has no visible instance replacement.");
