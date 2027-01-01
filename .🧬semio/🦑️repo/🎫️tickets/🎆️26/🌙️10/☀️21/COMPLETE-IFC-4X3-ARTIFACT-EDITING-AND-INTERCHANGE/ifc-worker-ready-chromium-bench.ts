/** ⚡ Measures worker readiness in Chromium for the monolithic and demand-loaded IFC packages. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {pathToFileURL} from "node:url";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const directory=resolve(import.meta.dirname,"🗑️generated");
const packages=[
 {id:"r406",root:resolve(directory,"r406-auth"),pin:"d79d91828cb84a23941b1dcec6b213ce9c10ce0a5460f90ef92aea16414b4611"},
 {id:"r409",root:resolve(directory,"r409-auth"),pin:"99d85cb515e27ac8841f8785a565e084bde4d3352f22c18849eadd7b578f2194"},
];
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const sites=[];
const browser=await chromium.launch();
try{
 for(const release of packages){
  await readPinnedStandaloneIfcSite(release.root,release.pin);
  const served=await serveStaticSite(release.root);
  const site={...release,...served};
  sites.push(site);
 }
 const entries=[];
 for(const site of sites){
  const context=await browser.newContext({serviceWorkers:"block"}),page=await context.newPage();
  const cdp=await context.newCDPSession(page);
  await cdp.send("Network.enable");
  await cdp.send("Network.setCacheDisabled",{cacheDisabled:true});
  await page.goto(site.origin);
  const measure=()=>page.evaluate(async()=>{
   const source=await fetch("./wall.ifc").then(response=>response.blob());
   const start=performance.now();
   const worker=new Worker(new URL("./edition-worker.js",location.href),{type:"module"});
   try{
    return await new Promise<{ready:number;detect:number}>((resolve,reject)=>{
     let ready=-1;
     const timer=setTimeout(()=>reject(Error("IFC worker startup benchmark expired")),15000);
     worker.onerror=event=>{clearTimeout(timer);reject(Error(event.message));};
     worker.onmessage=({data})=>{
      if(data.kind==="detect-ready"){
       ready=performance.now()-start;
       worker.postMessage({kind:"detect",source});
      }else if(data.kind==="detected"&&ready>0&&data.edition==="IFC4X3_ADD2"){
       clearTimeout(timer);
       resolve({ready,detect:performance.now()-start});
      }else if(data.kind.endsWith("error")){
       clearTimeout(timer);
       reject(Error(data.message??data.detail));
      }
     };
     worker.postMessage({kind:"detect-ready"});
    });
   }finally{worker.terminate();}
  });
  await measure();
  entries.push({site:site.id,measure,values:[] as Awaited<ReturnType<typeof measure>>[]});
 }
 for(let sample=0;sample<9;sample++){
  for(const entry of sample%2?[...entries].reverse():entries)entry.values.push(await entry.measure());
 }
 for(const entry of entries){
  assert.equal(entry.values.length,9);
  const medianOf=(key:"ready"|"detect")=>entry.values.map(value=>value[key]).sort((a,b)=>a-b)[4];
  console.log(JSON.stringify({release:entry.site,browser:browser.version(),values:entry.values,medianReady:medianOf("ready"),medianDetect:medianOf("detect")}));
 }
}finally{
 await browser.close();
 await Promise.all(sites.map(site=>closeStaticSite(site.server)));
}
