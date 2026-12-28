import assert from "node:assert/strict";
import {createServer} from "node:http";
import Ajv2020 from "ajv/dist/2020";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import {issuedWgpuScopePluginV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🟦️.ts";
import {hasIssuedWgpuScopeV1,readIssuedWgpuHubOriginV1,readIssuedWgpuScopeV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚀️browser-boot/🎫️issued-scope/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧬️schema/🔣️.json" with {type:"json"};
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧪️tests/🔣️.json" with {type:"json"};
const oracle=new Ajv2020({strict:false}).compile(schema);for(const row of cases){assert.equal(Boolean(oracle(row.value)),row.accepted,row.name);assert.equal(validateJsonSchemaSubset(schema,row.value).length===0,row.accepted,row.name);}
let handler:any;const server=createServer((req,res)=>handler(req,res,()=>{res.writeHead(418);res.end();}));await new Promise<void>(resolve=>server.listen(0,"127.0.0.1",resolve));const address=server.address();assert(address&&typeof address!=="string");const origin=`http://127.0.0.1:${address.port}`,hub="http://127.0.0.1:8787",scope={revision:"a".repeat(64),pluginIds:["base"]};let calls=0;
const lifetime=new AbortController();let cancelled!:()=>void;const cancelledStream=new Promise<void>(resolve=>{cancelled=resolve;});
const plugin=issuedWgpuScopePluginV1(origin,hub,async signal=>{signal.throwIfAborted();return scope;},async request=>{calls++;assert.equal(new URL(request.url).origin,origin);if(request.url.endsWith("/stream"))return new Response(new ReadableStream({start(controller){controller.enqueue(new TextEncoder().encode("first"));},cancel(){cancelled();}}));return new Response("bytes");},lifetime.signal);assert.deepEqual(plugin.transformIndexHtml(), [
  {tag:"meta",attrs:{name:"semio-issued-wgpu-scope",content:"v1"},injectTo:"head"},
  {tag:"meta",attrs:{name:"semio-issued-wgpu-hub-origin",content:hub},injectTo:"head"},
]);
const page = (value: string) => ({
  querySelector: (selector: string) => ({ getAttribute: () => selector.includes("hub-origin") ? value : "v1" }),
}) as never;
assert(hasIssuedWgpuScopeV1(page(hub)));
assert(!hasIssuedWgpuScopeV1({querySelector:()=>null} as never));
assert.equal(readIssuedWgpuHubOriginV1(page(hub),new URL(origin)), hub);
assert.equal(readIssuedWgpuHubOriginV1(page("http://non-local.test"),new URL(origin)), undefined);
plugin.configureServer({middlewares:{use:fn=>{handler=fn;}}});
const original=globalThis.fetch;try{const ok=await original(origin+schema.$defs.Policy.const.endpoint);assert.deepEqual(await ok.json(),{...scope,hubOrigin:hub});const foreign=await original(origin+schema.$defs.Policy.const.endpoint,{headers:{origin:"https://foreign.test"}});assert.equal(foreign.status,404);assert.equal((await original(origin+schema.$defs.Policy.const.endpoint+"?x=1")).status,404);assert.equal((await original(origin+"/_semio/hub/trusted-catalog/plugin-modules?x=1")).status,404);assert.equal((await original(origin+"/_semio/hub/trusted-catalog/plugin-modules-other")).status,418);const streamed=await original(origin+"/_semio/hub/trusted-catalog/plugin-modules");assert.equal(await streamed.text(),"bytes");assert.equal(calls,1);globalThis.fetch=((input:any,init:any)=>original(typeof input==="string"&&input.startsWith("/")?origin+input:input,init)) as typeof fetch;assert.deepEqual(await readIssuedWgpuScopeV1(new AbortController().signal),{...scope,hubOrigin:hub});const pending=await original(origin+"/_semio/hub/trusted-catalog/plugin-modules/stream"),reader=pending.body!.getReader();assert.equal(new TextDecoder().decode((await reader.read()).value),"first");lifetime.abort();await Promise.race([cancelledStream,new Promise((_,reject)=>setTimeout(()=>reject(Error("stream not cancelled")),2000))]);await reader.cancel().catch(()=>{});}finally{globalThis.fetch=original;server.closeAllConnections();await new Promise<void>(resolve=>server.close(()=>resolve()));}
console.log("actual Node adapter and browser scope reader: TCP scope, cross-origin refusal, stream and independent schema cases passed");
