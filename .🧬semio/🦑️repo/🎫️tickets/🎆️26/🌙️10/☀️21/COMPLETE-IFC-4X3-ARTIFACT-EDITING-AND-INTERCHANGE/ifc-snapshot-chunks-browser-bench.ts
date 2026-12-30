/** ⏱️ Paired browser-only transport probe, not a production protocol. */
import assert from "node:assert/strict";
import {readFile,mkdir,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const output=resolve(import.meta.dirname,"🗑️generated/snapshot-chunks-probe");await mkdir(output,{recursive:true});
const result=await Bun.build({entrypoints:[resolve(import.meta.dirname,"ifc-snapshot-chunks-worker.ts"),resolve(import.meta.dirname,"ifc-snapshot-chunks-compact.ts")],outdir:output,target:"browser",format:"esm",naming:"[name].js"});if(!result.success)throw Error(String(result.logs));await writeFile(resolve(output,"index.html"),"<!doctype html><meta charset=utf-8><title>Snapshot transfer probe</title>");
const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc"),bytes=await readFile(file);assert.equal(createHash("sha256").update(bytes).digest("hex"),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);const {server,origin}=await serveStaticSite(output),browser=await chromium.launch(),rows:any[]=[];
try{for(const mode of ["native","chunks","chunks","native","native","chunks"]){
 const page=await browser.newPage();await page.goto(origin);
 const row=await page.evaluate(async({source,mode})=>{
  const {decodeSnapshot}=await import("/ifc-snapshot-chunks-compact.js");const worker=new Worker("/ifc-snapshot-chunks-worker.js",{type:"module"});let last=0,maxGap=0,raf=0,started=performance.now(),parsed=0,transferStart=0,readMax=0,decodeMax=0,progress=0,reported:any;const longTasks:number[]=[];const observer=new PerformanceObserver(list=>{for(const entry of list.getEntries())longTasks.push(entry.duration)});observer.observe({entryTypes:["longtask"]});
  const tick=(t:number)=>{if(last)maxGap=Math.max(maxGap,t-last);last=t;raf=requestAnimationFrame(tick)};raf=requestAnimationFrame(tick);
  const queue:any[]=[],waiters:((v:any)=>void)[]=[];const deliver=(x:any)=>{const wait=waiters.shift();if(wait)wait(x);else queue.push(x)};worker.onmessage=e=>{const at=performance.now(),data=e.data;readMax=Math.max(readMax,performance.now()-at);deliver(data)};worker.onerror=e=>deliver({kind:"error",message:e.message});
  const next=()=>queue.length?Promise.resolve(queue.shift()):new Promise<any>(resolve=>waiters.push(resolve));
  worker.postMessage({kind:"start",source,mode});let snapshot:any;
  try{
   const first=await next();if(first.kind!=="parsed")throw Error(JSON.stringify(first));parsed=performance.now()-started;transferStart=performance.now();
   if(mode==="native"){const data=await next();if(data.kind!=="native")throw Error(JSON.stringify(data));snapshot=data.snapshot}
   else {
    async function* chunks(){while(true){const data=await next();if(data.kind==="done"){reported=data;return}if(data.kind!=="chunk")throw Error(JSON.stringify(data));const chunkStarted=performance.now();yield data.chunk;decodeMax=Math.max(decodeMax,performance.now()-chunkStarted);worker.postMessage({kind:"ack"})}}
    snapshot=await decodeSnapshot(chunks(),{progress:()=>progress++});
   }
   const transferMs=performance.now()-transferStart;await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));cancelAnimationFrame(raf);
   const json=JSON.stringify(snapshot,(_k,v)=>typeof v==="bigint"?{__bigint:v.toString()}:typeof v==="number"&&Object.is(v,-0)?{__negativeZero:true}:v);const encoded=new TextEncoder().encode(json);const hash=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",encoded)),b=>b.toString(16).padStart(2,"0")).join("");
   return{mode,parsed,transferMs,maxGap,readMax,decodeMax,longTasks,progress,reported,hash,jsonBytes:encoded.byteLength};
  }finally{observer.disconnect();cancelAnimationFrame(raf);worker.terminate()}
 },{source:bytes.toString("utf8"),mode});rows.push(row);console.log(JSON.stringify(row));await page.close();
 }
 assert.equal(new Set(rows.map(r=>r.hash)).size,1);console.log(JSON.stringify({browser:browser.version(),fixtureSha256:createHash("sha256").update(bytes).digest("hex"),runs:rows.length}));
}finally{await browser.close();await closeStaticSite(server)}
