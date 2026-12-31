/** 🔍 Correlates cache activation and native worker traffic during repeated IFC4 imports. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const [directory,pin]=process.argv.slice(2);
assert.ok(directory&&pin);
await readPinnedStandaloneIfcSite(directory,pin);
const input=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy/energy-4.ifc");
const original=await readFile(input,"utf8");
const fixture=Buffer.from(original.replace("(#8,#9,#10,#11)","(#8,#9,#10,#11,#999994)").replace("ENDSEC;\nEND-ISO-10303-21;","#999994=IFCSIUNIT(*,.THERMODYNAMICTEMPERATUREUNIT.,$,.KELVIN.);\nENDSEC;\nEND-ISO-10303-21;"));
assert.notDeepEqual(fixture,Buffer.from(original));
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const {origin,server}=await serveStaticSite(directory);
let failures=0;
try{
  for(const [sample,delay] of [0,20,60,120,240,480,0,45,90].entries()){
    const browser=await chromium.launch();
    try{
      const page=await browser.newPage({acceptDownloads:true});
      page.setDefaultTimeout(7500);
      const path=(url:string)=>new URL(url).pathname;
      const events:unknown[]=[];
      page.on("pageerror",error=>events.push(["error",error.message]));
      page.on("requestfailed",request=>events.push(["failed",path(request.url()),request.failure()?.errorText]));
      page.on("response",response=>{
        const url=path(response.url());
        if(/edition-worker|offline[.]js/.test(url))events.push(["response",url,response.status(),response.fromServiceWorker()]);
      });
      page.on("worker",worker=>events.push(["worker",path(worker.url())]));
      await page.addInitScript(()=>{
        const state=globalThis as typeof globalThis&{controlTimes?:number[]};
        state.controlTimes=[];
        navigator.serviceWorker?.addEventListener("controllerchange",()=>state.controlTimes?.push(performance.now()));
      });
      await page.goto(origin);
      await page.goto(page.url());
      await page.locator("#language").selectOption("de");
      await page.locator("#editor").waitFor({state:"visible"});
      if(delay)await Bun.sleep(delay);
      const start=performance.now();
      try{
        await page.locator("#file").setInputFiles({name:"energy.ifc",mimeType:"application/x-ifc",buffer:fixture});
        await page.locator("#entity:enabled").waitFor();
        await page.locator("#entity-search").fill("3251");
        await page.locator("#entity").selectOption("3251");
        await page.locator("#inspect-properties").click();
        await page.locator("#property-selector").selectOption("o:5896:5895:5891");
        assert.match((await page.locator("#property-type").textContent())??"",/Projekteinheit: K/u);
        await page.locator("#earlier-property-check").click();
        await page.locator("#property-apply:enabled").waitFor();
        await page.locator("#property-number").fill("-2,5");
        await page.locator("#language").selectOption("en");
        await page.locator("#property-apply").click();
        await page.locator("#undo:enabled").waitFor();
        const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
        const changed=Buffer.from(fixture.toString().replace("IFCTHERMODYNAMICTEMPERATUREMEASURE(291.15)","IFCTHERMODYNAMICTEMPERATUREMEASURE(-25.E-1)"));
        assert.deepEqual(await readFile(await file.path()),changed);
        console.log(JSON.stringify({sample,delay,timing:Math.round(performance.now()-start),events}));
      }catch(error){
        failures++;
        const observed=await page.evaluate(()=>({
          status:document.querySelector("#status")?.textContent,
          progress:document.querySelector("#operation-status")?.textContent,
          ctrl:!!navigator.serviceWorker?.controller,
          times:(globalThis as typeof globalThis&{controlTimes?:number[]}).controlTimes,
        })).catch(()=>undefined);
        console.log(JSON.stringify({sample,delay,observed,events,error:String(error).slice(0,2000)}));
      }
    }finally{await browser.close();}
  }
}finally{await closeStaticSite(server);}
assert.equal(failures,0);
