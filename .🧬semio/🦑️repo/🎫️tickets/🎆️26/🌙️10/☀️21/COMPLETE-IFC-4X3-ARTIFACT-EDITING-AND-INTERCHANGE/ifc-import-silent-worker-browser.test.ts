/** 🛑 Exercises cancellation of a silent IFC4.3 preview worker against an authenticated package. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-import-silent-worker-cases.json";
import schema from "./ifc-import-silent-worker-cases.schema.json";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site";
const ticket=import.meta.dirname,site=resolve(process.env.IFC_POC_TEST_DIR??resolve(ticket,"🗑️generated/r364-auth")),pin=process.env.IFC_POC_TEST_MANIFEST??"47a9e5e5a024f8da8f7033bedcec0848c548d071748c8ec91735532b65c9bb96";
const before=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),next=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
if(!new Ajv({strict:true}).validate(schema,cases))throw Error("Invalid neutral silent-worker cases");
for(const {phase,expectProgress} of cases)test("cancel silent preview "+phase+" preserves draft and retries",async()=>{
 if(await Bun.file(resolve(site,".ifc-poc.json")).exists())await readPinnedStandaloneIfcSite(site,pin);else expect((await inspectStandaloneIfcPages(site)).sha256).toBe(pin);const {origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const Native=window.Worker;
   const witness={armed:false,phase:"",created:0,observed:false,terminated:false,progress:""};
   (window as any).silentPreview=witness;
   window.Worker=class extends Native{
    target:boolean;
    constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.target=witness.armed&&++witness.created===2}
    set onmessage(handler:((this:Worker,event:MessageEvent)=>any)|null){
     if(!this.target||!handler){super.onmessage=handler;return}
     super.onmessage=(event:MessageEvent)=>{
      if(witness.phase==="before-ready"){witness.observed=true;return}
      if(event.data?.kind==="detect-ready"){handler.call(this,event);return}
      if(!witness.observed&&event.data?.kind==="progress"){witness.progress=event.data.phase;witness.observed=true;handler.call(this,event)}
     };
    }
    get onmessage(){return super.onmessage}
    terminate(){if(this.target){witness.terminated=true;witness.armed=false}return super.terminate()}
   } as typeof Worker;
  });
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles(before);await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44");
  await page.locator("#name").fill("Unapplied prior draft");await page.locator("#name").blur();
  await page.evaluate(phase=>Object.assign((window as any).silentPreview,{armed:true,phase,created:0}),phase);
  await page.locator("#file").setInputFiles(next);await page.locator("#replace-model-confirm:visible").click();
  try{await page.waitForFunction(()=>(window as any).silentPreview.observed)}catch(error){throw Error(JSON.stringify(await page.evaluate(()=>({w:(window as any).silentPreview,status:document.querySelector("#status")?.textContent,cancel:(document.querySelector("#cancel") as HTMLButtonElement)?.disabled,entity:(document.querySelector("#entity") as HTMLSelectElement)?.value}))),{cause:error})}
  const witness=await page.evaluate(()=>(window as any).silentPreview);expect(witness.created).toBe(2);if(expectProgress)expect(witness.progress).toBeTruthy();
  expect(await page.locator("#status").isVisible()).toBe(true);expect((await page.locator("#status").innerText()).length).toBeGreaterThan(0);expect(await page.getByRole("button",{name:"Cancel",exact:true}).isEnabled()).toBe(true);
  await page.locator("#cancel:enabled").click();await page.locator("#entity-search:enabled").waitFor({timeout:5000});
  expect(await page.evaluate(()=>(window as any).silentPreview.terminated)).toBe(true);if(await page.locator("#ifc-import-retry").count())expect(await page.locator("#ifc-import-retry").isHidden()).toBe(true);
  expect(await page.locator("#entity").inputValue()).toBe("44");expect(await page.locator("#name").inputValue()).toBe("Unapplied prior draft");
  await page.locator("#file").setInputFiles(next);await page.locator("#replace-model-confirm:visible").click();
  await page.locator('#entity option[value="293"]').waitFor({state:"attached",timeout:15000});await page.locator("#entity").selectOption("293");await page.locator("#export:enabled").waitFor();
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);const actual=await readFile((await file.path())!),original=await readFile(next);expect(actual).toEqual(original);expect(createHash("sha256").update(actual).digest("hex")).toBe("b74d0d65041f5bd4d990129e31b546eddf6f722a70fd5a66ed83763a2bbecd02");
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
