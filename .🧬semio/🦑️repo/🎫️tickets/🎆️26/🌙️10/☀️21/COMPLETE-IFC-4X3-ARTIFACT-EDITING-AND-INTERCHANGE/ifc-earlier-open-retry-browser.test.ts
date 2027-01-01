/** 🛟 Isolated shortened-deadline test of the actual earlier-edition initial open. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
const site=resolve(import.meta.dirname,"🗑️generated/ifc-earlier-open-probe"),pin="753dd07f0a88ad06536e7e9fce3963fbdac547e8c2f5f76cdb365d56aec91368";
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
for(const phase of ["before-progress","after-progress"] as const)test("earlier initial open "+phase+" times out safely and retries",async()=>{
 expect((await inspectStandaloneIfcPages(site)).sha256).toBe(pin);
 const {origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const Native=window.Worker,w={armed:false,phase:"",created:0,observed:false,forwarded:0,terminated:false,request:"",late:undefined as undefined|(()=>void)};
   (window as any).earlierSilent=w;
   window.Worker=class extends Native{
    target:boolean;
    constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.target=w.armed&&++w.created===2}
    postMessage(data:any,...rest:any[]){if(this.target)w.request=data?.kind;return Reflect.apply(super.postMessage,this,[data,...rest])}
    set onmessage(handler:((this:Worker,event:MessageEvent)=>any)|null){
     if(!this.target||!handler){super.onmessage=handler;return}
     super.onmessage=(event:MessageEvent)=>{
      if(!w.late)w.late=()=>handler.call(this,event);
      if(w.phase==="after-progress"&&!w.observed&&event.data?.kind==="progress"){w.observed=true;w.forwarded++;handler.call(this,event);return}
      w.observed=true;
     }
    }
    get onmessage(){return super.onmessage}
    terminate(){if(this.target){w.terminated=true;w.armed=false}return super.terminate()}
   } as typeof Worker;
  });
  const original=await readFile(fixture);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles(fixture);await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44");await page.waitForFunction(()=>(document.querySelector("#name") as HTMLTextAreaElement)?.value==="floor");
  await page.locator("#name").fill("Draft retained");await page.locator("#name").blur();
  await page.evaluate(phase=>Object.assign((window as any).earlierSilent,{armed:true,phase,created:0}),phase);
  await page.locator("#file").setInputFiles({name:"replacement.ifc",mimeType:"application/octet-stream",buffer:original});await page.locator("#replace-model-confirm:visible").click();
  await page.waitForFunction(()=>(window as any).earlierSilent.observed);expect(await page.evaluate(()=>(window as any).earlierSilent.request)).toBe("open");if(phase==="after-progress")expect(await page.evaluate(()=>(window as any).earlierSilent.forwarded)).toBe(1);
  await page.locator("#ifc-import-retry:visible").waitFor({timeout:8000});expect(await page.evaluate(()=>(window as any).earlierSilent.terminated)).toBe(true);
  expect(await page.locator("#entity").inputValue()).toBe("44");expect(await page.locator("#name").inputValue()).toBe("Draft retained");
  await page.evaluate(()=>(window as any).earlierSilent.late());expect(await page.locator("#ifc-import-retry").isVisible()).toBe(true);
  await page.locator("#ifc-import-retry").click();await page.locator("#replace-model-confirm:visible").click();await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("replacement.ifc"));
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").click()]),bytes=await readFile((await file.path())!);
  expect(bytes).toEqual(original);expect(createHash("sha256").update(bytes).digest("hex")).toBe("c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885");
 }finally{await browser.close();await closeStaticSite(server)}
},45000);
