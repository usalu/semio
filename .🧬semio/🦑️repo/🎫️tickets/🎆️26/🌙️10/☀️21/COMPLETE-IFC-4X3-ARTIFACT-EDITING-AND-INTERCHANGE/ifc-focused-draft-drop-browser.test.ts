/** 📥 Tests focused name draft replacement through drop and the real file chooser. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-focused-draft-cases.json";
import schema from "./ifc-focused-draft-cases.schema.json";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site";
const site=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/r364-auth")),pin=process.env.IFC_POC_TEST_MANIFEST??"47a9e5e5a024f8da8f7033bedcec0848c548d071748c8ec91735532b65c9bb96";
const prior=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),next=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
if(!new Ajv({strict:true}).validate(schema,cases))throw Error("Invalid neutral focused-draft cases");
for(const {method,outcome} of cases)test("focused draft "+method+" "+outcome,async()=>{
 if(await Bun.file(resolve(site,".ifc-poc.json")).exists())await readPinnedStandaloneIfcSite(site,pin);else expect((await inspectStandaloneIfcPages(site)).sha256).toBe(pin);const {origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();await page.locator("#file").setInputFiles(prior);
  await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44");await page.waitForFunction(()=>(document.querySelector("#name") as HTMLTextAreaElement)?.value==="floor");
  const source=await readFile(next),field=page.locator("#name");
  const start=async()=>{
   await field.focus();expect(await field.evaluate(e=>document.activeElement===e)).toBe(true);
   if(method.startsWith("drop"))await page.evaluate(bytes=>{const transfer=new DataTransfer();transfer.items.add(new File([new Uint8Array(bytes)],"replacement.ifc",{type:"application/octet-stream"}));window.dispatchEvent(new DragEvent("dragover",{bubbles:true,cancelable:true,dataTransfer:transfer}));window.dispatchEvent(new DragEvent("drop",{bubbles:true,cancelable:true,dataTransfer:transfer}))},[...source]);
   else{const [chooser]=await Promise.all([page.waitForEvent("filechooser"),page.locator("#filelabel").click()]);await chooser.setFiles(next)}
  };
  await field.fill("Unapplied prior draft");if(outcome==="keep-then-replace"){await start();await page.locator("#replace-model-keep:visible").click();expect(await field.inputValue()).toBe("Unapplied prior draft");expect(await page.locator("#entity").inputValue()).toBe("44")}
  if(outcome==="refuse-blur")await page.evaluate(()=>{const e=document.querySelector("#name") as HTMLTextAreaElement;e.addEventListener("blur",()=>{e.value="Changed during blur";e.dispatchEvent(new Event("input",{bubbles:true}))},{once:true})});
  await start();if(outcome==="refuse-blur"){expect(await page.locator("#replace-model").isVisible()).toBe(false);expect(await page.locator("#entity").inputValue()).toBe("44");expect(await field.inputValue()).toBe("Changed during blur");return}
  if(outcome==="refuse"){await page.evaluate(()=>{const e=document.querySelector("#name") as HTMLTextAreaElement;e.value="Changed after prompt";e.dispatchEvent(new Event("input",{bubbles:true}))});await page.locator("#replace-model-confirm:visible").click();expect(await page.locator("#entity").inputValue()).toBe("44");expect(await field.inputValue()).toBe("Changed after prompt");expect(await page.locator('#entity option[value="293"]').count()).toBe(0);return}
  await page.locator("#replace-model-confirm:visible").click();await page.locator('#entity option[value="293"]').waitFor({state:"attached",timeout:10000});await page.locator("#entity").selectOption("293");
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").click()]);const output=await readFile((await file.path())!);expect(output).toEqual(source);expect(createHash("sha256").update(output).digest("hex")).toBe("b74d0d65041f5bd4d990129e31b546eddf6f722a70fd5a66ed83763a2bbecd02");
 }finally{await browser.close();await closeStaticSite(server)}
},45000);
