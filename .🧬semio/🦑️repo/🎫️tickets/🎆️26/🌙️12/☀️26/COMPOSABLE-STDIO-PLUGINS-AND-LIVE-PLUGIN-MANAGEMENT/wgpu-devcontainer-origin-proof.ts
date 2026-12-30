import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {EventEmitter} from "node:events";
import {createServer} from "node:http";
import {Database} from "bun:sqlite";
import ts from "typescript";
import {PLAYGROUND_BUILD_TARGETS} from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎮️playgrounds/🟦️.ts";
import {issuedWgpuScopePluginV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🟦️.ts";
import {readIssuedWgpuHubOriginV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚀️browser-boot/🎫️issued-scope/🟦️.ts";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧪️tests/🌐️forwarded.json" with {type:"json"};

const config=JSON.parse(readFileSync(".devcontainer/devcontainer.json","utf8"));
const playground=PLAYGROUND_BUILD_TARGETS.find(row=>row.variant==="s");assert(playground);
assert.equal(config.containerEnv.DEVCONTAINER,"true");
assert.equal(playground.ports.wgpu,6066);
assert(config.forwardPorts.includes(playground.ports.wgpu));
assert.equal(config.portsAttributes[String(playground.ports.wgpu)].label,"s wgpu");
const testPath="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🎫️issued-scope/🧪️tests/🌐️forwarded.test.ts";assert.equal(ts.createSourceFile(testPath,readFileSync(testPath,"utf8"),ts.ScriptTarget.Latest,true).parseDiagnostics.length,0);
let handler:any;const server=createServer((request,response)=>handler(request,response,()=>{response.writeHead(418);response.end();}));await new Promise<void>(resolve=>server.listen(0,"0.0.0.0",resolve));const address=server.address();assert(address&&typeof address!=="string");const nativeOrigin=`http://127.0.0.1:${address.port}`,hub="http://127.0.0.1:8787",scope={revision:"a".repeat(64),pluginIds:["base"]},lifetime=new AbortController(),seen:string[]=[];
const plugin=issuedWgpuScopePluginV1(nativeOrigin,hub,async signal=>{signal.throwIfAborted();return scope;},async request=>{seen.push(request.url);return new Response("ok");},lifetime.signal,true);plugin.configureServer({middlewares:{use:fn=>{handler=fn;}}});
const tags=plugin.transformIndexHtml(),document={querySelectorAll(selector:string){const name=/^meta\[name="([^"]+)"\]$/.exec(selector)?.[1],tag=tags.find(row=>row.attrs.name===name);return tag?[{getAttribute:(key:string)=>key==="content"?tag.attrs.content:null}]:[];}} as unknown as Document;
const page=(origin:string)=>new URL(origin);assert.equal(readIssuedWgpuHubOriginV1(document,page("http://localhost:62001")),hub);assert.equal(readIssuedWgpuHubOriginV1(document,page("http://127.0.0.1:62001")),hub);assert.equal(readIssuedWgpuHubOriginV1(document,page("http://[::1]:62001")),hub);assert.throws(()=>readIssuedWgpuHubOriginV1(document,page("https://localhost:62001")), /issued WGPU scope invalid/);assert.throws(()=>readIssuedWgpuHubOriginV1(document,page("http://foreign.test:62001")), /issued WGPU scope invalid/);
try{
 const send=(path:string,host:string,origin?:string,site?:string)=>fetch(nativeOrigin+path,{headers:{host,...origin?{origin}:{},...site?{"sec-fetch-site":site}:{}}});
 const path="/_semio/wgpu/issued-plugin-scope",forwarded="http://localhost:62001";
 const db=new Database(":memory:");try{for(const row of cases){const decision=db.query("select (? in ('localhost:62001','127.0.0.1:62001','[::1]:62001') and ? = 'http://' || ? and ? in ('same-origin','none')) as accepted").get(row.host,row.origin,row.host,row.site) as {accepted:number};assert.equal(Boolean(decision.accepted),row.accepted,row.name);assert.equal((await send(path,row.host,row.origin,row.site)).status,row.accepted?200:404,row.name);}}finally{db.close();}
 let response=await send(path,"localhost:62001",forwarded);assert.equal(response.status,200);assert.deepEqual(await response.json(),{...scope,hubOrigin:hub});
 assert.equal((await send(path,"127.0.0.1:62001","http://127.0.0.1:62001")).status,200);assert.equal((await send(path,"[::1]:62001","http://[::1]:62001")).status,200);
 response=await send("/_semio/hub/trusted-catalog/plugin-modules","localhost:62001",forwarded);assert.equal(response.status,200);assert.equal(await response.text(),"ok");assert.equal(seen.length,1);
 assert.equal((await send(path,"evil.test:62001","http://evil.test:62001")).status,404);assert.equal((await send(path,"localhost:62001","http://localhost:62002")).status,404);assert.equal((await send(path,"localhost","http://localhost")).status,404);assert.equal((await send(path+"?x=1","localhost:62001",forwarded)).status,404);
 const spoof=await new Promise<number>(resolve=>{const request=Object.assign(new EventEmitter(),{url:path,method:"GET",headers:{host:"localhost:62001",origin:forwarded,"x-forwarded-for":"127.0.0.1"},socket:{remoteAddress:"192.0.2.1"}}),response=Object.assign(new EventEmitter(),{destroyed:false,headersSent:false,writeHead(status:number){this.headersSent=true;resolve(status);},end(){},destroy(){}});handler(request,response,()=>resolve(418));});assert.equal(spoof,404);
}finally{lifetime.abort();server.closeAllConnections();await new Promise<void>(resolve=>server.close(()=>resolve()));}
console.log("actual devcontainer config and wildcard TCP adapter: forwarded origin, refusal and foreign peer passed; no container launch asserted");
