import { strict as assert } from "node:assert";
import { createWgpuHubDiscoveryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/📇️hub-discovery/🟦️.ts";
const hash="a".repeat(64);
const row=(id:string,deps:unknown[])=>({pluginId:id,packageId:"semio:"+id,version:"1.0.0",bundleSha256:hash,componentSha256:hash,descriptorByteSha256:hash,receiptSha256:hash,bundleByteLength:100,entry:"index.js",extendsPluginId:null,dialectArtifactKinds:[],tags:[],dependencies:deps});
let catalog={schema:"semio.os.plugin-module-index/v1",generationId:hash,modules:[row("required",[]),row("optional-owner",[{pluginId:"required",version:"=1.0.0"},{pluginId:"missing",version:"=1.0.0",activation:"on-demand"}]),row("bad",[{pluginId:"missing",version:"=1.0.0"}])]};
const original=structuredClone(catalog);
const owner=createWgpuHubDiscoveryV1({pluginIds:["required","optional-owner","bad"]},{catalog:async()=>catalog as never});
const signal=new AbortController().signal;
try {
 const snapshot=await owner.read(signal);
 assert.deepEqual(snapshot.plugins.map(row=>row.pluginId),["required","optional-owner"]);
 assert.deepEqual(snapshot.plugins[1]!.dependencies,[{pluginId:"required",version:"=1.0.0"}]);
 assert.deepEqual(catalog,original);
 catalog.modules[1]!.dependencies.push({pluginId:"another",version:"=1.0.0",activation:"on-demand"});
 await assert.rejects(owner.check("optional-owner",snapshot.admissionId,signal),/identity changed/);
 const next=await owner.read(signal);
 assert.notEqual(next.admissionId,snapshot.admissionId);
 console.log("required-only Hub projection preserves full source identity and required admission");
} finally {owner.close();}
