import {expect,test} from "bun:test";
import {chromium,webkit,type Page} from "playwright";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const engine=process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium;
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/ifc4-real-edit-b"));
if(process.env.IFC_POC_TEST_DIR)await readPinnedStandaloneIfcSite(directory,process.env.IFC_POC_TEST_MANIFEST??"");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️nakagin-capsule-tower/🏢️nakagin-capsule-tower.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const download=async(page:Page)=>{const [f]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return await readFile((await f.path())!)};
const select=async(page:Page)=>{await page.locator("#inspect-properties").click();await page.locator("#property-selector option").first().waitFor({state:"attached"});const opts=page.locator("#property-selector option");let match="";for(let i=0;i<await opts.count();i++){const o=opts.nth(i);if((await o.textContent())?.includes("rotation"))match=await o.getAttribute("value")??""}expect(match).not.toBe("");await page.locator("#property-selector").selectOption(match)};
test("actual IFC4 real edit updates retained bytes, undo and redo",async()=>{const {origin,server}=await serveStaticSite(directory),browser=await engine.launch();try{const source=await readFile(fixture),context=await browser.newContext({acceptDownloads:true}),page=await context.newPage();page.setDefaultTimeout(45000);const errors:string[]=[];page.on("pageerror",e=>errors.push(String(e)));await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"nakagin.ifc",mimeType:"application/x-ifc",buffer:source});await page.waitForFunction(()=>!(document.querySelector("#entity") as HTMLSelectElement).disabled);await page.locator("#entity").selectOption("16976");await select(page);expect(await page.locator("#property-number").inputValue()).toBe("90");await page.getByRole("button",{name:"Check editing",exact:true}).click();await page.locator("#property-number").fill("1e309");await page.locator("#property-apply").click();expect(await page.locator("#property-status").textContent()).toContain("invalid or too long");expect(await page.locator("#undo").isDisabled()).toBe(true);await page.locator("#property-number").fill("9.10E1");await page.locator("#property-apply").click();await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);const edited=await download(page),expected=Buffer.from(source.toString().replace("IFCREAL(90.)","IFCREAL(91.)"));expect(edited).toEqual(expected);await writeFile(resolve(import.meta.dirname,"🗑️generated/ifc4-real-browser-edit.ifc"),edited);await page.locator("#undo").click();await page.waitForFunction(()=>!(document.querySelector("#redo") as HTMLButtonElement).disabled);expect(await download(page)).toEqual(source);await page.locator("#redo").click();await page.waitForFunction(()=>(document.querySelector("#redo") as HTMLButtonElement).disabled);expect(await download(page)).toEqual(edited);await page.locator("#draft-save").click();await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.includes("Local draft saved"));const restored=await page.context().newPage();await restored.goto(origin);await restored.locator("#language").selectOption("en");await restored.locator("#editor").waitFor({state:"visible"});await restored.locator("#draft-resume").click();await restored.locator("#draft-documents").selectOption({index:0});await restored.locator("#draft-revisions").selectOption({index:0});await restored.locator("#draft-open").click();await restored.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.includes("Restored revision"));await restored.locator("#entity").selectOption("16976");await select(restored);expect(await restored.locator("#property-number").inputValue()).toBe("91");expect(await download(restored)).toEqual(edited);await restored.locator("#undo").click();await restored.waitForFunction(()=>!(document.querySelector("#redo") as HTMLButtonElement).disabled);expect(await download(restored)).toEqual(source);await restored.close();expect(errors).toEqual([])}finally{await browser.close();await closeStaticSite(server)}},120000);

test("shared real property cannot be edited from its occurrence",async()=>{const {origin,server}=await serveStaticSite(directory),browser=await engine.launch();try{const original=await readFile(fixture,"utf8"),end=original.lastIndexOf("ENDSEC;"),source=original.slice(0,end)+"#999999=IFCPROPERTYSET('0VVVVVVVVVVVVVVVVVVVVV',$,'Shared',$,(#25317));\n"+original.slice(end),page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(45000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"shared-synthetic.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});await page.waitForFunction(()=>!(document.querySelector("#entity") as HTMLSelectElement).disabled);await page.locator("#entity").selectOption("16976");await select(page);await page.getByRole("button",{name:"Check editing",exact:true}).click();await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("cannot be edited"));expect(await page.locator("#property-apply").isDisabled()).toBe(true);expect(await page.locator("#undo").isDisabled()).toBe(true);expect(await download(page)).toEqual(Buffer.from(source))}finally{await browser.close();await closeStaticSite(server)}},120000);

test("German decimals preserve native bytes and history for an equivalent real",async()=>{
 const {origin,server}=await serveStaticSite(directory),browser=await engine.launch();
 try{
  const source=await readFile(fixture),page=await browser.newPage({acceptDownloads:true});
  const edited=Buffer.from(source.toString().replace("IFCREAL(90.)","IFCREAL(91.5)"));
  expect(edited.equals(source)).toBe(false);
  page.setDefaultTimeout(15000);
  await page.goto(origin);
  await page.locator("#language").selectOption("de");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"nakagin.ifc",mimeType:"application/x-ifc",buffer:source});
  await page.locator("#entity:enabled").waitFor();
  await page.locator("#entity").selectOption("16976");
  const apply=async(value:string)=>{
   await select(page);
   await page.getByRole("button",{name:"Bearbeitung prüfen",exact:true}).click();
   await page.locator("#property-apply:enabled").waitFor();
   await page.locator("#property-number").fill(value);
   await page.locator("#property-apply").click();
   await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("Eigenschaft aktualisiert"),undefined,{timeout:4000}).catch(async cause=>{
    throw Error(JSON.stringify({field:await page.locator("#property-number").inputValue(),propertyStatus:await page.locator("#property-status").textContent(),globalStatus:await page.locator("#status").textContent()}),{cause});
   });
  };
  await apply("90,00");
  expect(await page.locator("#undo").isDisabled()).toBe(true);
  expect(await page.locator("#redo").isDisabled()).toBe(true);
  expect(await download(page)).toEqual(source);
  await apply("91,5");
  expect(await page.locator("#undo").isEnabled()).toBe(true);
  expect(await download(page)).toEqual(edited);
  await page.locator("#undo").click();
  await page.locator("#redo:enabled").waitFor();
  expect(await download(page)).toEqual(source);
 }finally{await browser.close();await closeStaticSite(server)}
},90000);
