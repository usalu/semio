/** 🪟 Edit one authentic selected-type Reference and retain occurrence read-only semantics. */
import { expect,test } from "bun:test";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Page } from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/ifc4-type-label-a"));
const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const download=async(page:Page)=>{const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await file.path())!)};
test("selected IFC4 window type edits one label and reports inherited scope",async()=>{
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();try{
  const context=await browser.newContext({acceptDownloads:true}),page=await context.newPage(),source=await readFile(fixture);page.setDefaultTimeout(12000);
  await page.goto(origin);await page.locator("#language").selectOption("de");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles(fixture);
  const choose=async(id:string)=>{await page.locator("#entity-search:enabled").fill(id);await page.locator(`#entity option[value="${id}"]`).waitFor({state:"attached"});await page.locator("#entity").selectOption(id)};
  await choose("169");await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="t:169::168:166"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("t:169::168:166");
  expect(await page.locator("#property-value").inputValue()).toBe("W-120");await page.locator("#earlier-property-check").click();await page.locator("#property-apply:enabled").waitFor();
  expect(await page.locator("#earlier-type-scope").textContent()).toContain("3 Vorkommen");await page.locator("#language").selectOption("en");expect(await page.locator("#earlier-type-scope").textContent()).toContain("3 occurrences");
  await page.locator("#property-apply").click();await page.locator("#inspect-properties:enabled").waitFor();expect(await page.locator("#undo").isDisabled()).toBe(true);expect(await download(page)).toEqual(source);
  await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="t:169::168:166"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("t:169::168:166");await page.locator("#earlier-property-check").click();await page.locator("#property-apply:enabled").waitFor();
  await page.locator("#property-value").fill("W-121");await page.locator("#property-apply").click();await page.locator("#undo:enabled").waitFor();
  const expected=Buffer.from(source.toString().replace("IFCLABEL('W-120')","IFCLABEL('W-121')")),edited=await download(page);expect(edited).toEqual(expected);await writeFile(resolve(import.meta.dirname,"🗑️generated/ifc4-type-label-browser.ifc"),edited);
  await page.locator("#undo").click();await page.locator("#redo:enabled").waitFor();expect(await download(page)).toEqual(source);
  await page.locator("#redo").click();await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled&&(document.querySelector("#redo") as HTMLButtonElement).disabled&&!(document.querySelector("#export") as HTMLButtonElement).disabled);expect(await download(page)).toEqual(edited);
  await page.locator("#draft-save").click();await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.includes("Local draft saved"));const restored=await context.newPage();await restored.goto(origin);await restored.locator("#language").selectOption("en");await restored.locator("#editor").waitFor({state:"visible"});await restored.locator("#draft-resume").click();await restored.locator("#draft-documents").selectOption({index:0});await restored.locator("#draft-revisions").selectOption({index:0});await restored.locator("#draft-open").click();await restored.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.includes("Restored revision"));expect(await download(restored)).toEqual(edited);await restored.close();
  await choose("437");await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="t:169:901:168:166"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("t:169:901:168:166");expect(await page.locator("#property-value").inputValue()).toBe("W-121");expect(await page.locator("#earlier-property-check").isHidden()).toBe(true);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
test("shared type label is refused without editing or changing source",async()=>{
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();try{
  const original=await readFile(fixture,"utf8"),source=Buffer.from(original.replace("ENDSEC;\nEND-ISO-10303-21;","#999991=IFCPROPERTYSET('0VVVVVVVVVVVVVVVVVVVVV',$,'Other',$,(#166));\nENDSEC;\nEND-ISO-10303-21;")),page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(12000);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"shared.ifc",mimeType:"application/x-ifc",buffer:source});
  await page.locator("#entity-search:enabled").fill("169");await page.locator('#entity option[value="169"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("169");await page.locator("#inspect-properties").click();await page.locator('#property-selector option[value="t:169::168:166"]').waitFor({state:"attached"});await page.locator("#property-selector").selectOption("t:169::168:166");await page.locator("#earlier-property-check").click();await page.getByText("This property cannot be edited.").waitFor({state:"visible"});
  expect(await page.locator("#property-apply").isDisabled()).toBe(true);expect(await page.locator("#earlier-type-scope").isHidden()).toBe(true);expect(await download(page)).toEqual(source);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
