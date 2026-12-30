import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { checkFrameWorkerCarrierCensus, renderFrameWorker } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts";
const bundleRoot=fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript",import.meta.url));
const projected=Bun.argv.includes("--projected");
let content:string;
if (projected) {
  const renderer=new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/",import.meta.url);
  const repoRoot=fileURLToPath(new URL("../../../../../../../",import.meta.url));
  const { deriveWgpuBrowserClosure }=await import(new URL("🔭️browser-closure/🟦️.ts",renderer).href);
  const { renderWgpuBrowserBundles }=await import(new URL("🟦️.ts",renderer).href);
  const taxonomy=JSON.parse(await readFile(join(repoRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"),"utf8"));
  const profile=taxonomy.generatorContracts["wgpu-frame-worker"].packageGeneration.browserProfile;
  const entries=profile.entries.filter((entry:{id:string})=>entry.id==="frame-worker");
  const derived=await deriveWgpuBrowserClosure(repoRoot,{...profile,entries});
  const byteOrder=(a:string,b:string)=>Buffer.compare(Buffer.from(a),Buffer.from(b));
  const sourceModulePaths=[...new Set<string>([...profile.sourceModulePaths,...derived.modules])].sort(byteOrder);
  const workspaceImports=Object.fromEntries(Object.entries({...profile.workspaceImports,...derived.workspaceImports}).sort(([a],[b])=>byteOrder(a,b)));
  const result=await renderWgpuBrowserBundles(repoRoot,{...profile,sourceModulePaths,workspaceImports},{entryIds:["frame-worker"],taxonomy});
  assert.equal(result.nodes.length,1);
  content=result.nodes[0]!.content;
}else content=(await renderFrameWorker(bundleRoot)).content;
for(const marker of ["semioWgpuWorkerBootstrap","semioWgpuRetirePlugin","semioWgpuPrepareScopedPluginReload","plugin-reload.owner-changed","plugin-unload.lifecycle-busy"]) assert(content.includes(marker),marker);
if(Bun.argv.includes("--inspect-carrier")) {
  let module="";
  for(const line of content.split(String.fromCharCode(10))){
    if(/^\/\/.*\.(?:tsx?|js|json)$/.test(line))module=line;
    if(/credential/iu.test(line))console.log(JSON.stringify({module,source:line.trim().slice(0,200)}));
  }
}
const scratch=await mkdtemp(fileURLToPath(new URL("./🗑️generated/worker-proof-",import.meta.url)));
try {
  const bundle=join(scratch,"packages","ts");
  const staged=resolve(bundle,"../../🎞️frame-worker/🤖️generated/🟨️.js");
  await mkdir(dirname(staged),{recursive:true});
  await writeFile(staged,content);
  checkFrameWorkerCarrierCensus(bundle);
} finally {
  await rm(scratch,{recursive:true});
}
const browserExecutable=Bun.argv.find(arg=>arg.startsWith("--browser-executable="))?.slice("--browser-executable=".length);
if(browserExecutable){
  const {launchChromium}=await import("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts");
  const probeScript=[
    'import "/frame-worker.js";',
    'let refusal;',
    'try { await globalThis.semioWgpuRetirePlugin("unmounted-proof-owner"); } catch (error) { refusal = error.message; }',
    'const record={extensionId:"proof.absent",directoryName:"proof",version:"1.0.0",label:{native:{en:"Proof",de:"Test"},reuse:{en:"Proof",de:"Test"}},extends:"host",moduleUrl:"/proof.js",packageHash:"a".repeat(64),installedAt:1};',
    'globalThis.semioWgpuSyncExtensionRecords(JSON.stringify({storeId:"b".repeat(32),revision:1,extensions:[record]}));',
    'const unknown=JSON.parse(await globalThis.semioWgpuRetirePluginGroup("[]",undefined,JSON.stringify(["unknown"])));',
    'const result=JSON.parse(await globalThis.semioWgpuRetirePluginGroup("[]",undefined,JSON.stringify([record.extensionId])));',
    'let auto;try{await globalThis.semioWgpuInstallPlugin(record.extensionId,false)}catch(error){auto=error.message}',
    'postMessage({install:typeof globalThis.semioWgpuInstallPlugin,reload:typeof globalThis.semioWgpuPrepareScopedPluginReload,refusal,unknown,result,suppressed:globalThis.semioWgpuPluginSuppressed(record.extensionId),auto});',
  ].join(String.fromCharCode(10));
  const types={"Content-Type":"text/javascript"};
  const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
    const path=new URL(request.url).pathname;
    if(path==="/frame-worker.js")return new Response(content,{headers:types});
    if(path==="/probe.js")return new Response(probeScript,{headers:types});
    return new Response("<!doctype html><meta charset=utf-8><title>Semio worker proof</title>",{headers:{"Content-Type":"text/html"}});
  }});
  try{
    const browser=await launchChromium({executablePath:browserExecutable,timeout:10_000});
    try{
      const page=await browser.newPage();
      await page.goto(server.url.href,{timeout:10_000});
      const observed=await page.evaluate(async ()=>{
        const worker=new Worker("/probe.js",{type:"module"});
        try{
          return await new Promise((resolve,reject)=>{
            const signal=AbortSignal.timeout(10_000);
            signal.addEventListener("abort",()=>reject(signal.reason),{once:true});
            worker.addEventListener("message",event=>resolve(event.data),{once:true,signal});
            worker.addEventListener("error",event=>reject(Error(event.message)),{once:true,signal});
          });
        }finally{worker.terminate();}
      });
      assert.deepEqual(observed,{install:"function",reload:"function",refusal:"plugin-unload.unavailable: unmounted-proof-owner",unknown:[[],"plugin-unload.unavailable: unknown"],result:[["proof.absent"],null],suppressed:true,auto:"plugin-install.suppressed: proof.absent"});
      console.log("The emitted frame worker registered its plugin doors and refused an unavailable owner in Chromium "+browser.version());
    }finally{await browser.close();}
  }finally{await server.stop(true);}
}
const emitted=createHash("sha256").update(content).digest("hex");
console.log((projected?"Projected":"Declared")+" exact browser worker emitted "+Buffer.byteLength(content)+" bytes, SHA-256 "+emitted);
