/** 🌐 One bounded Chromium probe of the ticket-only virtual IFC2X3 UI. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
const allowed=new Map([[resolve(import.meta.dirname,"🗑️generated/r368-a"),"76ac4d2cbe88e3b3774d42ae2bbcc1417fdfa4559fb93d2b02e0337748dd2ae6"],[resolve(import.meta.dirname,"🗑️generated/r369-a"),"8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8"]]);
const selected=process.env.IFC_POC_TEST_DIR,overridePin=process.env.IFC_POC_TEST_MANIFEST;if(Boolean(selected)!==Boolean(overridePin))throw Error("Provide both candidate directory and manifest pin");
const site=selected?resolve(selected):resolve(import.meta.dirname,"🗑️generated/r368-a"),pin=overridePin??allowed.get(site)!;if(allowed.get(site)!==pin)throw Error("Unapproved normal package pin");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("Pinned normal IFC2X3 initial open, edit and exact export",async()=>{
 expect((await inspectStandaloneIfcPages(site)).sha256).toBe(pin);
 const source=await Bun.file(fixture).text(),{origin,server}=await serveStaticSite(site),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{const original=Worker.prototype.postMessage,w={opens:0,opened:0,progress:0};(window as any).normalOpenWitness=w;Worker.prototype.postMessage=function(data:any,...rest:any[]){if(data?.kind==="open"&&data.edition==="IFC2X3"&&data.preview===true){w.opens++;this.addEventListener("message",(event:MessageEvent)=>{if(event.data?.kind==="progress"&&typeof event.data.phase==="string"&&Number.isFinite(event.data.completed)&&Number.isFinite(event.data.total))w.progress++;if(event.data?.kind==="opened")w.opened++})}return Reflect.apply(original,this,[data,...rest])}});
  await page.goto(origin);
  await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles(fixture);await page.locator("#entity-search:enabled").fill("44");await page.locator('#entity option[value="44"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("44");
  const witnessed=await page.evaluate(()=>(window as any).normalOpenWitness);expect(witnessed.opens).toBe(1);expect(witnessed.opened).toBe(1);expect(witnessed.progress).toBeGreaterThan(0);expect(await page.locator("#ifc-import-retry").isHidden()).toBe(true);
  await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="o:50:49:47"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("o:50:49:47");
  await page.locator("#earlier-property-check").click();await page.locator("#property-apply:enabled").waitFor();
  const field=page.locator("#property-value"),retry=page.locator("#earlier-property-revalidate");await field.fill("Pending fire rating");
  await page.locator("#inspect-materials").click();await page.locator('#material-rows button[data-material-id="52"]').waitFor({state:"visible"});await page.locator("#material-create-title").click();await page.locator("#material-create-name").fill("Changed concrete");await page.locator("#material-create-apply").click();
  await retry.waitFor({state:"visible"});expect(await field.inputValue()).toBe("Pending fire rating");expect(await field.evaluate(e=>(e as HTMLTextAreaElement).readOnly)).toBe(true);expect(await page.locator("#property-apply").isDisabled()).toBe(true);
  await retry.focus();await retry.click();await page.locator("#property-apply:enabled").waitFor();expect(await field.inputValue()).toBe("Pending fire rating");expect(await field.evaluate(e=>document.activeElement===e)).toBe(true);
  await page.locator("#property-apply").click();await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("Property updated"));
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]),bytes=await readFile((await download.path())!);
  expect(createHash("sha256").update(source).digest("hex")).toBe("c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885");
  expect(createHash("sha256").update(bytes).digest("hex")).toBe("a23913661ae55dbaf8292964196314be18a8173204c43f9dc79c8ad17e02ea9a");
  expect(bytes.toString()).toBe(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('Pending fire rating')"));
  const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
  const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();try{const id=api.OpenModel(bytes);try{expect(api.GetModelSchema(id)).toBe("IFC2X3");expect(api.GetLine(id,47).NominalValue.value).toBe("Pending fire rating");expect(api.GetLine(id,52).Name.value).toBe("Changed concrete")}finally{api.CloseModel(id)}}finally{api.Dispose()}
 }finally{await browser.close();await closeStaticSite(server)}
},45000);
