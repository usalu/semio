/** 🌐 Checks the real worker and accessible inspection controls together. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/depth-inspection-app")),fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("read depth on demand in both languages and reject unsupported bodies",async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;
 if(pin){
  if(await Bun.file(resolve(dir,".ifc-poc.json")).exists())await readPinnedStandaloneIfcSite(dir,pin);
  else expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
}
 const {origin,server}=await serveStaticSite(dir),browser=await chromium.launch();
 try{const source=await readFile(fixture);for(const language of ["en","de"]){const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(30000);const errors:string[]=[];page.on("pageerror",error=>errors.push(String(error)));await page.goto(origin);await page.locator("#language").selectOption(language);await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"psets.ifc",mimeType:"application/x-ifc",buffer:source});await page.waitForFunction(()=>!(document.querySelector("#entity") as HTMLSelectElement).disabled);await page.locator("#entity").selectOption("512");const output=page.locator("#ifc-column-depth-inspection");expect(await output.textContent()).toBe("");await page.getByRole("button",{name:language==="de"?"Tiefe ablesen":"Read depth"}).click();await page.waitForFunction(text=>document.querySelector("#ifc-column-depth-inspection")?.textContent===text,language==="de"?"Extrusionstiefe: 3. m":"Extrusion depth: 3. m");const alternate=language==="de"?"en":"de";await page.locator("#language").selectOption(alternate);expect(await output.textContent()).toBe(alternate==="de"?"Extrusionstiefe: 3. m":"Extrusion depth: 3. m");await page.locator("#language").selectOption(language);expect(await page.locator("#undo").isDisabled()).toBe(true);expect(await page.locator("#ifc-column-depth").inputValue()).toBe("");const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);expect(await readFile((await file.path())!)).toEqual(source);await page.locator("#ifc-column-depth").fill(".5");await page.locator("#ifc-column-depth-apply").click();await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);await page.getByRole("button",{name:language==="de"?"Tiefe ablesen":"Read depth"}).click();await page.waitForFunction(text=>document.querySelector("#ifc-column-depth-inspection")?.textContent===text,language==="de"?"Extrusionstiefe: 0.5 m":"Extrusion depth: 0.5 m");await page.locator("#entity").selectOption("520");expect(await output.textContent()).toBe("");await page.getByRole("button",{name:language==="de"?"Tiefe ablesen":"Read depth"}).click();await page.waitForFunction(text=>document.querySelector("#ifc-column-depth-inspection")?.textContent===text,language==="de"?"Tiefe für diesen Körper nicht verfügbar.":"Depth is unavailable for this body.");expect(errors).toEqual([]);await page.close()}}
 finally{await browser.close();await closeStaticSite(server)}
},120000);
