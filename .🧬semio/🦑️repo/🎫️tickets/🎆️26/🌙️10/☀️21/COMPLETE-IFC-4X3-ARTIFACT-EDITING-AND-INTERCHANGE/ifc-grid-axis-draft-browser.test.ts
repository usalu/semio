import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Browser,type Page} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import cases from "./ifc-grid-axis-authoring-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("native unset grid tag resumes as a local draft with reversible source bytes",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const original=await Bun.file(fixture).text();
 const absent=original.replace(cases.recordBefore,cases.recordBefore.replace("'5'","$"));
 expect(absent!==original).toBe(true);
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const context=await browser.newContext({viewport:{width:390,height:844},acceptDownloads:true});
  const boot=async(page:Page)=>{
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("de");
   await page.locator("#editor").waitFor({state:"visible"});
  };
  const readAxis=async(page:Page)=>{
   await page.locator("#entity").selectOption(String(cases.grid));
   await page.getByRole("button",{name:"Rasterachsen untersuchen",exact:true}).click();
   await page.getByRole("combobox",{name:"Rasterachse",exact:true}).selectOption(String(cases.axis));
   return page.getByRole("textbox",{name:"Achsenbezeichnung",exact:true});
  };
  const download=async(page:Page)=>{
   const transfer=page.waitForEvent("download");
   await page.locator("#export").click();
   return Bun.file(await (await transfer).path()).text();
  };
  const page=await context.newPage();
  await boot(page);
  await page.locator("#file").setInputFiles(fixture);
  const tag=await readAxis(page);
  expect(await tag.inputValue()).toBe(cases.previous);
  await page.getByRole("button",{name:"Achsenbezeichnung entfernen",exact:true}).click();
  await page.locator("#undo:not(:disabled)").waitFor();
  expect(await tag.inputValue()).toBe("");
  expect((await download(page))===absent).toBe(true);
  await page.locator("#draft-save").click();
  await page.locator("#draft-status").waitFor({state:"visible"});
  const restored=await context.newPage();
  await boot(restored);
  await restored.locator("#draft-resume").click();
  await restored.locator("#draft-documents").selectOption({index:0});
  await restored.locator("#draft-revisions").selectOption({index:0});
  await restored.locator("#draft-open").click();
  await restored.locator("#undo:not(:disabled)").waitFor();
  expect((await download(restored))===absent).toBe(true);
  expect(await (await readAxis(restored)).inputValue()).toBe("");
  await restored.locator("#undo").click();
  await restored.locator("#redo:not(:disabled)").waitFor();
  expect((await download(restored))===original).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
