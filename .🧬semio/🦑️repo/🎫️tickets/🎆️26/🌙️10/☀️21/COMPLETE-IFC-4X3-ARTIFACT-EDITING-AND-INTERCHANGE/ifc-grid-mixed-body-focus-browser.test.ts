import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("Focus Selection uses the same body frame with reference axes on or off",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const source=await readFile(fixture),{server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
 try {
  const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});page.setDefaultTimeout(15000);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"grid.ifc",mimeType:"application/octet-stream",buffer:source});
  await page.locator("#entity").selectOption("293");await page.locator("#view-direction").selectOption("top");
  const ready=()=>page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const focus=page.locator("#focus-selection"),axes=page.locator("#reference-axes"),view=page.locator("#view");
  expect(await focus.isEnabled()).toBe(true);
  await focus.click();await ready();
  const baseline=await view.evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
  await axes.click();await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="true");await ready();
  await focus.click();await ready();
  await axes.click();await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false");await ready();
  const actual=await view.evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
  expect(actual).toBe(baseline);
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile(await download.path())).toEqual(source);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
