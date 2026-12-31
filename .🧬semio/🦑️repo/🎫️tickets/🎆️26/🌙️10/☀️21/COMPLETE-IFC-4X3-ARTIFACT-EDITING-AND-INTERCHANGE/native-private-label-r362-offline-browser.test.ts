/** 🌐 One bounded Chromium probe of the ticket-only virtual IFC2X3 UI. */
import {expect,test} from "bun:test";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
const site=resolve(import.meta.dirname,"🗑️generated/held-r362"),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("IFC2X3 retained property draft survives material edit and is rechecked before apply",async()=>{
 const source=await Bun.file(fixture).text(),{origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 let listening=true;
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);await page.goto(origin);
  await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles(fixture);await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44");
  await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="o:50:49:47"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("o:50:49:47");
  await page.locator("#earlier-property-check").click();await page.locator("#property-apply:enabled").waitFor();
  const field=page.locator("#property-value"),retry=page.locator("#earlier-property-revalidate");await field.fill("Pending fire rating");
  await page.locator("#inspect-materials").click();await page.locator('#material-rows button[data-material-id="52"]').waitFor({state:"visible"});await page.locator("#material-create-title").click();await page.locator("#material-create-name").fill("Changed concrete");await page.locator("#material-create-apply").click();
  await retry.waitFor({state:"visible"});expect(await field.inputValue()).toBe("Pending fire rating");expect(await field.evaluate(e=>(e as HTMLTextAreaElement).readOnly)).toBe(true);expect(await page.locator("#property-apply").isDisabled()).toBe(true);
  await retry.focus();await retry.click();await page.locator("#property-apply:enabled").waitFor();expect(await field.inputValue()).toBe("Pending fire rating");expect(await field.evaluate(e=>document.activeElement===e)).toBe(true);
  await page.locator("#property-apply").click();await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("Property updated"));
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]),bytes=await readFile((await download.path())!);
  expect(bytes.toString()).toBe(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('Pending fire rating')"));
  const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
  const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();try{const id=api.OpenModel(bytes);try{expect(api.GetModelSchema(id)).toBe("IFC2X3");expect(api.GetLine(id,47).NominalValue.value).toBe("Pending fire rating");expect(api.GetLine(id,52).Name.value).toBe("Changed concrete")}finally{api.CloseModel(id)}}finally{api.Dispose()}
  await page.locator("#draft-save:enabled").click();await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");await page.waitForFunction(()=>!!navigator.serviceWorker.controller);await closeStaticSite(server);listening=false;
  const nav=await page.reload();expect(nav?.fromServiceWorker()).toBe(true);await restoreProbeDraft(page);
  const save=async()=>{const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").click()]);return readFile((await file.path())!)};
  expect(await save()).toEqual(bytes);await page.locator("#undo:enabled").click();await page.locator("#redo:enabled").waitFor();expect((await save()).toString()).toBe(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');"));
  await page.locator("#undo:enabled").click();expect((await save()).toString()).toBe(source);await page.locator("#redo:enabled").click();await page.locator("#redo:enabled").click();expect(await save()).toEqual(bytes);
 }finally{await browser.close();if(listening)await closeStaticSite(server)}
},60000);
