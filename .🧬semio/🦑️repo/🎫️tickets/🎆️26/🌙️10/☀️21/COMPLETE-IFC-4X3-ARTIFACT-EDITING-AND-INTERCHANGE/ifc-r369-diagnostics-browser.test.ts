/** 🔎 Checks unsupported texture translation and the now-supported repeating transform. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import vector from "./ifc-diagnostics-browser.json";
const directory=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
if(directory!==resolve(import.meta.dirname,"🗑️generated/r369-a")||pin!=="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8")throw Error("Expected exact normal R369 package");
const verify=async()=>expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const source=async(noncanonical:boolean)=>{
 let text=(await makeIfcTexturePreviewFixture({preserveTransform:true})).toString("utf8");
 const origin="#60=IFCCARTESIANPOINT((0.,0.));",transform="#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,48.);";
 expect(text.split(origin).length).toBe(2);expect(text.split(transform).length).toBe(2);
 if(noncanonical)text=text.replace(origin,"#60=IFCCARTESIANPOINT((0.25,0.));");
 return Buffer.from(text);
};
test("the viewport explains a noncanonical texture transform with its IFC identities",async()=>{
 await verify();const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage();page.setDefaultTimeout(10000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  const diagnostic=page.locator("#diagnostics");await page.locator("#sample").click();await page.locator("#entity").selectOption("16");expect(await diagnostic.isVisible()).toBe(false);
  await page.locator("#file").setInputFiles({name:"translated-texture.ifc",mimeType:"application/x-ifc",buffer:await source(true)});
  await page.locator("#entity").selectOption(vector.typeId);await page.locator("#type-preview").click();await diagnostic.locator("summary").click({timeout:5000});
  const detail=diagnostic.locator("li").filter({hasText:vector.code});const content=await detail.textContent();for(const reference of vector.references)expect(content).toContain(reference);
  await page.locator("#language").selectOption("de");expect(await diagnostic.locator("summary").textContent()).toContain(vector.germanLabel);expect(await detail.isVisible()).toBe(true);
  await page.locator("#type-preview").click();expect(await diagnostic.locator("li").filter({hasText:vector.code}).count()).toBe(0);
 }finally{await browser.close();await closeStaticSite(server)}
 await verify();
},45000);
test("the supported repeating texture transform opens without the unsupported diagnostic and exports exactly",async()=>{
 await verify();const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);const bytes=await source(false);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();await page.locator("#file").setInputFiles({name:"supported-texture.ifc",mimeType:"application/x-ifc",buffer:bytes});
  await page.locator("#entity").selectOption(vector.typeId);await page.locator("#type-preview").click();await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
  expect(await page.locator("#diagnostics li").filter({hasText:vector.code}).count()).toBe(0);
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").click()]);expect(await readFile((await file.path())!)).toEqual(bytes);
 }finally{await browser.close();await closeStaticSite(server)}
 await verify();
},45000);
