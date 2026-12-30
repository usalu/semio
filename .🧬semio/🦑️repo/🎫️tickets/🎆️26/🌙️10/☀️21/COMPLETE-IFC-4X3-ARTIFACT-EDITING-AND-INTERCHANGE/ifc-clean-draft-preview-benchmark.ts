/** ⏱️ Measures clean IFC draft restore and main-thread scheduling on the same retained source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const dirs=["r317-a","r318-a"].map(name=>resolve(import.meta.dirname,"🗑️generated",name));
const pins=["e11a3b5b5c15572f9b98f0bb3c2660392c400c2ead091d2f3a3517b92f9001a7","09029b6e9c27187a60ecd913ca4d4c3b2c3a43552501d5d9f13db833f22861f1"];
for(const [i,directory] of dirs.entries())assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pins[i]);
const fixture=resolve(root,"🧪️fixtures/official-cert/Infra-Landscaping.ifc"),input=await readFile(fixture);
const sha=(body:string|Uint8Array)=>createHash("sha256").update(body).digest("hex");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const servers=await Promise.all(dirs.map(directory=>serveStaticSite(directory)));
const browser=await chromium.launch();
const reports:unknown[]=[];
let priorFrame:string|undefined;
try{
  for(const n of [0,1,1,0,0,1]){
    const context=await browser.newContext({viewport:{width:1100,height:875},acceptDownloads:true});
    try{
      const page=await context.newPage();
      page.setDefaultTimeout(25000);
      await page.goto(servers[n].origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#file:visible").setInputFiles(fixture);
      await page.locator("#draft-save:enabled").press("Enter");
      await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
      await page.reload();
      await page.locator("#language").selectOption("en");
      await page.locator("#draft-resume:enabled").waitFor();
      let workerRequests=0;
      await page.exposeFunction("recordDraftWorker",()=>{workerRequests++;});
      await page.evaluate(()=>{
        const original=Worker.prototype.postMessage;
        Worker.prototype.postMessage=function(message:unknown,...args:unknown[]){
          if((message as {kind?:string}|null)?.kind==="ifc4x3-preview")void (window as any).recordDraftWorker();
          return Reflect.apply(original,this,[message,...args]);
        };
        let latest=performance.now(),max=0,samples=0;
        const timer=setInterval(()=>{const now=performance.now();max=Math.max(max,now-latest);latest=now;samples++;},16);
        (window as any).finishDraftAudit=()=>{clearInterval(timer);return {max,samples}};
      });
      const start=performance.now();
      await restoreProbeDraft(page);
      await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled);
      await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
      const elapsed=performance.now()-start,timers=await page.evaluate(()=>(window as any).finishDraftAudit());
      const image=sha(await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL()));
      priorFrame??=image;
      assert.equal(image,priorFrame);
      assert.equal(workerRequests,n);
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
      assert.deepEqual(await readFile(await asset.path()),input);
      reports.push({release:n?"R318":"R317",elapsed:Math.round(elapsed),maxTimerGap:Math.round(timers.max),samples:timers.samples,workerRequests});
    }finally{await context.close();}
  }
  console.log(JSON.stringify({fixture:"Infra-Landscaping.ifc",bytes:input.length,sourceSha256:sha(input),frameSha256:priorFrame,reports}));
}finally{await browser.close();await Promise.all(servers.map(({server})=>closeStaticSite(server)));}
