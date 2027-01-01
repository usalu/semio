/** 🛟 Tests isolated shortened worker deadlines, recovery and late-reply fencing. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
const site=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/ifc-liveness-grace-probe")),pin=process.env.IFC_POC_TEST_MANIFEST??"83893eaae42a4362bbf3e5c7028a0e3854d3f6564c9343dcc1023734586dd037";
const prior=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),next=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
for(const [phase,language] of [["detector-ready","en"],["preview-ready","de"],["preview-progress","en"],["preview-retire","en"]] as const)test("inactive "+phase+" preserves draft and retries",async()=>{
 expect((await inspectStandaloneIfcPages(site)).sha256).toBe(pin);
 const {origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const Native=window.Worker,w={armed:false,phase:"",created:0,observed:false,terminated:false,late:undefined as undefined|(()=>void),progress:""};
   (window as any).livenessProbe=w;
   window.Worker=class extends Native{
    target:boolean;
    constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.target=w.armed&&++w.created===(w.phase==="detector-ready"?1:2)}
    set onmessage(handler:((this:Worker,event:MessageEvent)=>any)|null){
     if(!this.target||!handler){super.onmessage=handler;return}
     super.onmessage=(event:MessageEvent)=>{
      if(w.phase==="preview-progress"&&event.data?.kind==="detect-ready"){handler.call(this,event);return}
      if(w.phase==="preview-progress"&&!w.observed&&event.data?.kind==="progress"){w.progress=event.data.phase;w.observed=true;w.late=()=>handler.call(this,event);handler.call(this,event);return}
      if(!w.late)w.late=()=>handler.call(this,event);
      w.observed=true;
     }
    }
    get onmessage(){return super.onmessage}
    terminate(){if(this.target){w.terminated=true;w.armed=false}return super.terminate()}
   } as typeof Worker;
  });
  await page.goto(origin);await page.locator("#language").selectOption(language);await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles(prior);await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44");await page.waitForFunction(()=>(document.querySelector("#name") as HTMLTextAreaElement)?.value==="floor");
  await page.locator("#name").fill("Pending before timeout");await page.locator("#name").blur();
  await page.evaluate(phase=>Object.assign((window as any).livenessProbe,{armed:true,phase,created:0}),phase);
  await page.locator("#file").setInputFiles(next);await page.locator("#replace-model-confirm:visible").click();
  await page.waitForFunction(()=>(window as any).livenessProbe.observed);
  expect(await page.getByRole("button",{name:language==="de"?"Abbrechen":"Cancel",exact:true}).isEnabled()).toBe(true);
  await page.locator("#ifc-import-retry:visible").waitFor({timeout:8000});
  expect(await page.locator("#ifc-import-retry").innerText()).toBe(language==="de"?"Import erneut versuchen":"Retry import");
  expect(await page.locator("#status").innerText()).toContain(language==="de"?"reagiert nicht":"stopped responding");
  expect(await page.evaluate(()=>(window as any).livenessProbe.terminated)).toBe(true);
  expect(await page.locator("#entity").inputValue()).toBe("44");expect(await page.locator("#name").inputValue()).toBe("Pending before timeout");
  expect(await page.evaluate(()=>typeof (window as any).livenessProbe.late)).toBe("function");await page.evaluate(()=>(window as any).livenessProbe.late());
  expect(await page.locator("#ifc-import-retry").isVisible()).toBe(true);
  if(phase==="preview-retire"){await page.locator("#apply:enabled").click();await page.locator("#undo:enabled").waitFor();expect(await page.locator("#ifc-import-retry").isHidden()).toBe(true);return}
  await page.locator("#ifc-import-retry").click();await page.locator("#replace-model-keep:visible").click();expect(await page.locator("#ifc-import-retry").isVisible()).toBe(true);
  await page.locator("#ifc-import-retry").click();await page.locator("#replace-model-confirm:visible").click();
  await page.locator('#entity option[value="293"]').waitFor({state:"attached",timeout:10000});await page.locator("#entity").selectOption("293");
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").click()]),bytes=await readFile((await file.path())!);
  expect(bytes).toEqual(await readFile(next));expect(createHash("sha256").update(bytes).digest("hex")).toBe("b74d0d65041f5bd4d990129e31b546eddf6f722a70fd5a66ed83763a2bbecd02");
 }finally{await browser.close();await closeStaticSite(server)}
},45000);
