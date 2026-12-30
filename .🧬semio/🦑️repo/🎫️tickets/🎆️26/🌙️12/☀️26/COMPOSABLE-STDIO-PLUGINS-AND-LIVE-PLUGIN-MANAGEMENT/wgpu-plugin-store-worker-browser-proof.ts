import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { PLUGIN_MODULE_STORE_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";
import { isWgpuPluginStoreWorkerRequestV1, WGPU_PLUGIN_STORE_WORKER_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/👷️plugin-store-worker/🌐️scope/🟦️.ts";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { runtimeBundleV1 } from "../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🔬️source/🟦️.ts";

const option=(prefix:string)=>Bun.argv.find(arg=>arg.startsWith(prefix))?.slice(prefix.length);
const browserExecutable=option("--browser-executable=");
const workerArtifact=option("--worker=");
const workerRoute=WGPU_PLUGIN_STORE_WORKER_V1.scriptRoute;
const workerPathname=new URL(workerRoute,"http://127.0.0.1").pathname;
const root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const workerEntry=fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️service-worker/🟦️.ts",import.meta.url));
const capabilityEntry=fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️capability/🟦️.ts",import.meta.url));
const capabilityBundle=await runtimeBundleV1({root,entrypoints:[capabilityEntry],target:"browser",format:"esm"});
assert(capabilityBundle.success && capabilityBundle.outputs.length===1);
const capabilityBody=await capabilityBundle.outputs[0]!.text();
let workerBody:string;
if(workerArtifact) workerBody=await readFile(workerArtifact,"utf8");
else{
  const bundle=await runtimeBundleV1({root,entrypoints:[workerEntry],target:"browser",format:"esm"});
  assert(bundle.success && bundle.outputs.length===1);
  workerBody=await bundle.outputs[0]!.text();
}

const probeRoute=PLUGIN_MODULE_STORE_V1.serveRoute+"/invalid";
let workerRequests=0,unintercepted=0;
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
  const path=new URL(request.url).pathname;
  if(path==="/store-capability.js")return new Response(capabilityBody,{headers:{"Content-Type":"text/javascript"}});
  if(path==="/unrelated-worker.js")return new Response(`self.addEventListener("install", event => event.waitUntil(self.skipWaiting())); self.addEventListener("activate", event => event.waitUntil(self.clients.claim()));`,{headers:{"Content-Type":"text/javascript"}});
  if(path===workerPathname){
    const admitted=isWgpuPluginStoreWorkerRequestV1(request.method,path,request.headers.get("service-worker")??undefined);
    if(admitted)workerRequests++;
    return new Response(workerBody,{headers:{"Content-Type":"text/javascript","Cache-Control":"no-store",...(admitted?{"Service-Worker-Allowed":"/"}:{})}});
  }
  if(path===probeRoute){unintercepted++;return new Response("worker did not claim the route",{status:500});}
  return new Response("<!doctype html><meta charset=utf-8><title>Semio plugin worker proof</title>",{headers:{"Content-Type":"text/html"}});
}});
try{
  const browser=await launchChromium({executablePath:browserExecutable,timeout:10_000});
  try{
    const page=await browser.newPage();
    const ordinary=await page.request.get(new URL(workerRoute,server.url).href);
    assert.equal(ordinary.headers()["service-worker-allowed"],undefined);
    await ordinary.dispose();
    await page.goto(server.url.href,{timeout:10_000});
    const result=await page.evaluate(async ({workerRoute,probeRoute})=>{
      const {requirePluginStoreControllerV1}=await import("/store-capability.js");
      const {registration,controller}=await requirePluginStoreControllerV1(navigator.serviceWorker,workerRoute);
      const signal=AbortSignal.timeout(10_000);
      const response=await fetch(probeRoute,{signal});
      const problem=await response.json();
      return {scope:registration.scope,controller:controller.scriptURL,stable:controller===navigator.serviceWorker.controller,status:response.status,problem:problem.error};
    },{workerRoute,probeRoute});
    assert.equal(result.scope,server.url.href);
    assert.equal(result.controller,new URL(workerRoute,server.url).href);
    assert.equal(result.stable,true);
    assert.equal(result.status,404);
    assert.equal(result.problem,"plugin-module-store.not-a-module-path");
    assert(workerRequests>0);
    assert.equal(unintercepted,0);
    const pluginWorkerRequests=workerRequests;
    const foreignPage=await browser.newPage();
    await foreignPage.goto(server.url.href,{timeout:10_000});
    const foreign=await foreignPage.evaluate(async workerRoute=>{
      const store=navigator.serviceWorker;
      const claimed=new Promise<void>((resolve,reject)=>{
        const signal=AbortSignal.timeout(5_000);
        signal.addEventListener("abort",()=>reject(signal.reason),{once:true});
        store.addEventListener("controllerchange",()=>resolve(),{once:true,signal});
      });
      const registration=await store.register("/unrelated-worker.js",{scope:"/"});
      await claimed;
      const controller=store.controller;
      const {requirePluginStoreControllerV1}=await import("/store-capability.js");
      let refusal;
      try { await requirePluginStoreControllerV1(store,workerRoute,3_000); }
      catch(error){ refusal=(error as Error).message; }
      return {refusal,unchanged:(await store.getRegistration("/"))===registration && store.controller===controller,script:store.controller?.scriptURL};
    },workerRoute);
    assert.equal(foreign.refusal,"the controlling service worker cannot serve verified plugin modules");
    assert.equal(foreign.unchanged,true);
    assert.equal(foreign.script,new URL("/unrelated-worker.js",server.url).href);
    assert.equal(workerRequests,pluginWorkerRequests);
    console.log("The real plugin service worker passed its production root admission and handled its module route in Chromium "+browser.version()+(workerArtifact?" using the supplied artifact":" using a direct source bundle")+". The unrelated root controller remained installed.");
  }finally{await browser.close();}
}finally{await server.stop(true);}
