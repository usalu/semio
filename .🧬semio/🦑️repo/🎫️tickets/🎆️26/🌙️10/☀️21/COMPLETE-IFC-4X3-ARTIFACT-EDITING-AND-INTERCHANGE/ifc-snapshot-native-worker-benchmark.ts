/** ⏱️ Paired R285 versus duplicate-parse diagnostic, with scoped CPU/heap caveats. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
const generated=resolve(import.meta.dirname,"🗑️generated"),baseline=resolve(generated,"r289-a"),candidate=resolve(process.env.IFC_POC_TEST_DIR??resolve(generated,"native-factor-a"));
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc"),bytes=await readFile(fixture);
const sha=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex");
assert.equal(sha(bytes),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
const verify=async()=>{assert.equal((await inspectStandaloneIfcPages(baseline)).sha256,"7d5338ba158006d102f1e45e54db84c02475a6824ebec26d68cd8c1428df58fc");assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,(process.env.IFC_POC_TEST_MANIFEST??"a8158df65e9f3e4d3ac9826f680ed54590de2797c411bee7e6f56ea88dd63b46"))};
await verify();
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const a=await serveStaticSite(baseline),b=await serveStaticSite(candidate),browser=await chromium.launch(),system=await browser.newBrowserCDPSession(),rows:any[]=[];
const procs=async()=>{const r=await system.send("SystemInfo.getProcessInfo");return new Map((r.processInfo as any[]).map(p=>[p.id,{cpu:p.cpuTime,type:p.type}]))};
try{
 for(const release of ["baseline","candidate","candidate","baseline","candidate","baseline","baseline","candidate","baseline","candidate"]){
  const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true}),server=release==="baseline"?a:b;
  try{
   const errors:string[]=[];page.on("pageerror",error=>errors.push(String(error)));
   await page.goto(server.origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
   const cdp=await page.context().newCDPSession(page);await cdp.send("Performance.enable");
   const metrics=async()=>Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map((m:any)=>[m.name,m.value]));
   const before=await metrics(),procBefore=await procs();
   await page.evaluate(()=>{let last=0,max=0;(window as any).__frameAudit={stop:()=>{cancelAnimationFrame(handle);return max}};let handle=requestAnimationFrame(function tick(now){if(last)max=Math.max(max,now-last);last=now;handle=requestAnimationFrame(tick)})});
   const start=performance.now();await page.locator("#file").setInputFiles(fixture);
   await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready"),null,{timeout:45000});
   await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled,null,{timeout:45000});
   await page.evaluate(()=>new Promise<void>(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done()))));
   const elapsed=performance.now()-start,frameGap=await page.evaluate(()=>(window as any).__frameAudit.stop()),after=await metrics(),procAfter=await procs();
   let cpuSeconds=0,common=0;for(const [id,p] of procAfter){const old=procBefore.get(id) as any;if(old){cpuSeconds+=Math.max(0,(p as any).cpu-old.cpu);common++}}
   const pixels=await page.locator("#view").evaluate(async(canvas:HTMLCanvasElement)=>{const rgba=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",rgba)),v=>v.toString(16).padStart(2,"0")).join("")});
   const status=await page.locator("#status").textContent();
   await page.locator("#diagnostics").evaluate((detail:HTMLDetailsElement)=>{detail.open=true;detail.dispatchEvent(new Event("toggle"))});
   const diagnostics=await page.locator("#diagnostic-rows").allTextContents();
   const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);assert.deepEqual(await readFile(await download.path()),bytes);assert.deepEqual(errors,[]);
   rows.push({release,elapsed,frameGap,mainTaskMs:((after.TaskDuration as number)-(before.TaskDuration as number))*1000,mainJsHeapAfter:after.JSHeapUsedSize,commonProcessCpuSeconds:cpuSeconds,commonProcessCount:common,processCounts:[procBefore.size,procAfter.size],pixels,status,diagnostics});console.log(JSON.stringify(rows.at(-1)));
  }finally{await page.close()}
 }
 for(const field of ["pixels","status","diagnostics"])assert.equal(new Set(rows.map(r=>JSON.stringify(r[field]))).size,1,field);
 const median=(values:number[])=>[...values].sort((a,b)=>a-b)[Math.floor(values.length/2)]!;
 console.log(JSON.stringify({browser:browser.version(),fixtureSha256:sha(bytes),summaries:Object.fromEntries(["baseline","candidate"].map(release=>{const r=rows.filter(x=>x.release===release);return[release,Object.fromEntries(["elapsed","frameGap","mainTaskMs","mainJsHeapAfter","commonProcessCpuSeconds"].map(field=>[field,median(r.map(x=>x[field]))]))]}))}));
 await verify();
}finally{await system.detach();await browser.close();await closeStaticSite(a.server);await closeStaticSite(b.server)}
