import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,realpath} from "node:fs/promises";
import {join,relative,resolve,sep} from "node:path";
import {addRuntimePreloadV1} from "./runtime-preload-plan";
process.env.PLAYWRIGHT_BROWSERS_PATH??=resolve(".🧬semio","🦑️repo","⚡️cache","tools","ms-playwright");
const {chromium,firefox,webkit}=await import("playwright");

const [siteArgument,browserArgument="chromium",network="plain",...extra]=process.argv.slice(2);
assert(siteArgument&&["chromium","firefox","webkit"].includes(browserArgument)&&["plain","throttled"].includes(network)&&extra.length===0);
assert(network!=="throttled"||browserArgument==="chromium","Throttling is available only in Chromium");
const site=await realpath(resolve(siteArgument));
const sha=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
const index=await readFile(join(site,"index.html")),manifest=JSON.parse(await readFile(join(site,"semio-site.json"),"utf8"));
assert.equal(manifest.site,"605681ad7aeaa06e");
assert.equal(sha(index),"f96edb1d6c2c95780cea027b279e33dec042223cc0a40b213ef3184ea6cc911d");
const runtime="/🧶️bundles/🖥️runtime-8Gvzun7N.js",runtimeFile=await readFile(join(site,runtime));
assert.equal(sha(runtimeFile),"d74b4e303d8d56b21487e820176e9bbc2ad87f2d370d57c525e8285c14da714b");
const html=index.toString("utf8"),variant=addRuntimePreloadV1(html,runtime,"/🧶️bundles/🚀️bootstrap-B3Kf7g7I.js");
let mode:"baseline"|"candidate"="baseline";
let requests:{path:string;at:number}[]=[];
const server=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
 const url=new URL(request.url);let path:string;try{path=decodeURIComponent(url.pathname)}catch{return new Response(null,{status:400})}
 if(path==="/")path="/index.html";
 requests.push({path,at:performance.now()});
 if(path==="/index.html")return new Response(mode==="candidate"?variant:html,{headers:{"content-type":"text/html; charset=utf-8","cache-control":"no-store"}});
 const file=resolve(site,"."+path),inside=relative(site,file);if(!inside||inside===".."||inside.startsWith(".."+sep))return new Response(null,{status:403});
 const asset=Bun.file(file);if(!await asset.exists())return new Response(null,{status:404});
 return new Response(asset,{headers:{"content-type":asset.type||"application/octet-stream","cache-control":"no-store"}});
}});
const browsers={chromium,firefox,webkit};
const browser=await browsers[browserArgument as keyof typeof browsers].launch();
try{
 for(mode of ["baseline","candidate"] as const){
  requests=[];
  const context=await browser.newContext({serviceWorkers:"block"}),page=await context.newPage();
  await page.addInitScript(()=>performance.setResourceTimingBufferSize(5000));
  const failures:string[]=[];page.on("pageerror",error=>failures.push(error.message));
  try{
   if(network==="throttled"){
    const cdp=await context.newCDPSession(page);await cdp.send("Network.enable");
    await cdp.send("Network.emulateNetworkConditions",{offline:false,latency:80,downloadThroughput:1600000/8,uploadThroughput:750000/8});
   }
   const started=performance.now();await page.goto(server.url.href,{waitUntil:"domcontentloaded",timeout:120000});
   await page.locator('[data-slot="window"][id="trinity-jack-editor"] [data-text-editor-ready="true"], [data-slot="window"][id="trinity-jack-editor"] textarea[id$=".editor"]').first().waitFor({timeout:600000});
   const readyMs=performance.now()-started;
   const resources=await page.evaluate(()=>performance.getEntriesByType("resource").map((item:any)=>({name:item.name,start:item.startTime,duration:item.duration,transfer:item.transferSize,encoded:item.encodedBodySize})));
   const runtimeRequests=requests.filter(row=>row.path===runtime),coreRequests=requests.filter(row=>row.path.endsWith("semio_hub_trinity_component.core.wasm.gz.bin"));
   assert.equal(runtimeRequests.length,1,"Runtime module was fetched more than once");assert.equal(coreRequests.length,1,"Primary core was fetched more than once");
   assert.deepEqual(failures,[]);
   console.log(JSON.stringify({mode,browser:browserArgument,network,site:manifest.site,readyMs,runtimeRequests:runtimeRequests.length,coreRequests:coreRequests.length,runtimeStartMs:runtimeRequests[0]!.at-started,coreStartMs:coreRequests[0]!.at-started,resources:resources.filter(row=>row.name.includes("runtime-8Gvzun7N")||row.name.includes("semio_hub_trinity_component.core.wasm.gz.bin"))}));
  }finally{await context.close()}
 }
}finally{await browser.close();server.stop(true)}
