import assert from "node:assert/strict";
import { createServer } from "node:http";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createExtensionStore, packExtensionPackage, semioExtensionStoreVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🟦️.ts";
import { extensionPackageFixtureV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏪️store/📥️installation/🧪️tests/🧫️fixtures/🟦️.ts";
import { createWgpuPageHostIo } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts";
const root=mkdtempSync(join(import.meta.dirname,"🗑️generated","groups-"));
const materializer=async input=>{writeFileSync(join(input.outDir,"module.js"),"export {};");return {moduleUrl:input.moduleDirectoryUrl+"/module.js"}};
const store=createExtensionStore({installRoot:root,repoRoot:root,materializer});
const fixture=extensionPackageFixtureV1({tags:["tools"]});
const installed=await store.installFromBytes(packExtensionPackage(fixture));
let handler;const server=createServer((req,res)=>handler(req,res,()=>{res.statusCode=404;res.end()}));
const plugin=semioExtensionStoreVitePlugin({installRoot:root,repoRoot:root,materializer,streams:()=>({route:()=>()=>{},publish:()=>{}})});
plugin.configureServer({middlewares:{use:value=>{handler=value}},httpServer:server});
await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
const original=globalThis.fetch,port=server.address().port;
try { globalThis.fetch=(url,init)=>original(new URL(String(url),"http://127.0.0.1:"+port),init);const host=createWgpuPageHostIo();let answer=JSON.parse(await host(JSON.stringify({op:"extension-store-groups"}),null,new AbortController().signal));assert.deepEqual(answer.groups,[{extensionId:installed.extensionId,packageHash:installed.packageHash,tags:["tools"],dependencies:fixture.manifest.dependencies}]);assert.deepEqual(answer.failures,[]);const descriptor=join(root,"📦️packages",installed.directoryName,installed.packageHash,"🔣️.json");writeFileSync(descriptor,"{}");answer=JSON.parse(await host(JSON.stringify({op:"extension-store-groups"}),null,new AbortController().signal));assert.equal(answer.groups.length,0);assert.equal(answer.failures[0].extensionId,installed.extensionId);assert.equal(answer.roster.revision,1);console.log("real loopback groups and refusal passed");}
finally {globalThis.fetch=original;plugin.closeBundle();await new Promise(resolve=>server.close(resolve));rmSync(root,{recursive:true,force:true});}
