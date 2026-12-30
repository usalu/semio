import cases from "./wgpu-store-groups.cases.json";
import assert from "node:assert/strict";
import { createWgpuPageHostIo, parseWgpuExtensionStoreGroups } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";
const record = { extensionId:"one", directoryName:"🧩️one", version:"1.0.0", extends:"host", moduleUrl:"/x", packageHash:"a".repeat(64), installedAt:1, label:{native:{en:"One",de:"Eins"},reuse:{en:"One",de:"Eins"}} };
const answer = { roster:{storeId:"b".repeat(32),revision:2,extensions:[record]}, groups:[{extensionId:"one",packageHash:record.packageHash,tags:["tools"],dependencies:[{pluginId:"host",version:"=1.0.0"}]}], failures:[] };
const inputs={valid:answer,missing:{...answer,groups:[]},duplicate:{...answer,failures:[{extensionId:"one",packageHash:record.packageHash,error:"bad"}]},"wrong-hash":{...answer,groups:[{...answer.groups[0],packageHash:"c".repeat(64)}]}};
for(const row of cases){let accepted=true;try{parseWgpuExtensionStoreGroups(inputs[row.case]);}catch{accepted=false}assert.equal(accepted,row.accepted,row.case)}
const original=globalThis.fetch; let seen: AbortSignal | undefined; let url="";
try { globalThis.fetch=async (input,init)=>{url=String(input);seen=init?.signal ?? undefined;return new Response(JSON.stringify(answer),{status:200})}; const controller=new AbortController(); const host=createWgpuPageHostIo(); assert.deepEqual(JSON.parse(await host(JSON.stringify({op:"extension-store-groups"}),null,controller.signal)),answer); assert.match(url,/groups=1/); controller.abort(); assert.equal(seen?.aborted,true); }
finally {globalThis.fetch=original;}
try { globalThis.fetch=(_input,init)=>new Promise((_resolve,reject)=>init!.signal!.addEventListener("abort",()=>reject(Error("cancelled")),{once:true})); const controller=new AbortController(); const pending=createWgpuPageHostIo()(JSON.stringify({op:"extension-store-groups"}),null,controller.signal); controller.abort(); assert.match(JSON.parse(await pending).error,/cancelled/); }
finally {globalThis.fetch=original;}
console.log("groups host proof passed");
