import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("official advanced BRep cube remains explicitly unavailable without changing IFC bytes",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const source=await readFile(fixture),{server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
 try {
  const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});page.setDefaultTimeout(15000);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles(fixture);await page.locator("#entity").selectOption("181");
  await page.waitForFunction(()=>!document.querySelector("#file")?.matches(":disabled"));
  await page.locator("#diagnostic-title").click();
  await page.waitForFunction(()=>!!document.querySelector("#diagnostic-rows")?.textContent?.trim());
  const state=await page.evaluate(()=>({status:document.querySelector("#status")?.textContent,rows:document.querySelector("#diagnostics")?.textContent,focus:(document.querySelector("#focus-selection") as HTMLButtonElement)?.disabled,png:(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled}));
  console.log(JSON.stringify(state));
  if(process.env.IFC_CUBE_EXPECT_RENDERED!=="1"){expect(state.focus).toBe(true);expect(state.png).toBe(true);expect(state.rows).toContain("IFCADVANCEDBREP")}
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile(await download.path())).toEqual(source);
  if(process.env.IFC_CUBE_EXPECT_RENDERED==="1"){expect(state.focus).toBe(false);expect(state.png).toBe(false)}
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
