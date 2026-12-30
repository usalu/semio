/** ⏱️ Pairs byte-authenticated builds on the same retained terrain across fresh Chromium pages. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";

const [baseline,pinA,candidate,pinB]=process.argv.slice(2);
const input=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc");
const bytes=await readFile(input);
assert.equal(createHash("sha256").update(bytes).digest("hex"),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
const verify=async()=>{
  assert.equal((await inspectStandaloneIfcPages(resolve(baseline!))).sha256,pinA);
  assert.equal((await inspectStandaloneIfcPages(resolve(candidate!))).sha256,pinB);
};
await verify();
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const a=await serveStaticSite(resolve(baseline!)),b=await serveStaticSite(resolve(candidate!));
const browser=await chromium.launch();
const rows:{release:string;ready:number;draw:number;frameGap:number;status:string;pixels:string;diagnostics:string[]}[]=[];
try{
  for(const origin of [a,b,b,a,b,a,a,b,a,b]){
    const release=origin===a?"baseline":"candidate";
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    try{
      const errors:string[]=[];
      page.on("pageerror",error=>errors.push(String(error)));
      await page.goto(origin.origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor({state:"visible"});
      await page.evaluate(()=>{
        let last=0,largest=0,handle=0;
        const tick=(now:number)=>{if(last)largest=Math.max(largest,now-last);last=now;handle=requestAnimationFrame(tick);};
        handle=requestAnimationFrame(tick);
        Object.assign(window,{__measureIfcFrames:()=>{cancelAnimationFrame(handle);return largest;}});
      });
      const started=performance.now();
      await page.locator("#file").setInputFiles(input);
      await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready"));
      const ready=performance.now()-started;
      await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled);
      await page.evaluate(()=>new Promise<void>(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done()))));
      const draw=performance.now()-started;
      const frameGap=await page.evaluate(()=>(window as unknown as {__measureIfcFrames:()=>number}).__measureIfcFrames());
      const pixels=await page.locator("#view").evaluate(async(canvas:HTMLCanvasElement)=>{
        const rgba=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
        if(!rgba.some((value,index)=>index%4===3&&value>0))throw Error("No rendered terrain");
        const digest=await crypto.subtle.digest("SHA-256",rgba);
        return Array.from(new Uint8Array(digest),byte=>byte.toString(16).padStart(2,"0")).join("");
      });
      const status=(await page.locator("#status").textContent())??"";
      await page.locator("#diagnostics").evaluate((detail:HTMLDetailsElement)=>{detail.open=true;detail.dispatchEvent(new Event("toggle"));});
      const diagnostics=await page.locator("#diagnostic-rows").allTextContents();
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      assert.deepEqual(await readFile((await download.path())!),bytes);
      assert.deepEqual(errors,[]);
      rows.push({release,ready,draw,frameGap,status,pixels,diagnostics});
      console.log(JSON.stringify(rows.at(-1)));
    }finally{await page.close();}
  }
  await verify();
  for(const key of ["status","pixels","diagnostics"] as const)assert.equal(new Set(rows.map(row=>JSON.stringify(row[key]))).size,1,key);
  const median=(values:number[])=>[...values].sort((a,b)=>a-b)[Math.floor(values.length/2)];
  const summaries=Object.fromEntries(["baseline","candidate"].map(release=>{
    const matched=rows.filter(row=>row.release===release);
    return [release,{ready:median(matched.map(row=>row.ready)),draw:median(matched.map(row=>row.draw)),frameGap:median(matched.map(row=>row.frameGap))}];
  }));
  console.log(JSON.stringify({browser:browser.version(),pinA,pinB,summaries}));
}finally{await browser.close();await closeStaticSite(a.server);await closeStaticSite(b.server);}
