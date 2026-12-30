/** ⌨️ Verifies keyboard focus across IFC preview refinement and retry. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {duplicateSlab} from "./ifc-refine-budget-fixture.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR??".");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/slab-openings.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("keyboard users can activate another available refinement from the same control",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
  const input=Buffer.from(duplicateSlab(await Bun.file(fixture).text()));
  const {server,origin}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try {
    const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"two-slabs.ifc",mimeType:"application/x-ifc",buffer:input});
    const refine=page.locator("#refine-openings");
    await refine.waitFor({state:"visible"});
    await refine.focus();
    await page.keyboard.press("Enter");
    await page.waitForFunction(()=>!(document.querySelector("#file") as HTMLInputElement).disabled);
    expect(await refine.isEnabled()).toBe(true);
    expect(await page.evaluate(()=>document.activeElement?.id)).toBe("refine-openings");
    await page.keyboard.press("Enter");
    await refine.waitFor({state:"hidden",timeout:35000});
    await page.waitForFunction(()=>!(document.querySelector("#file") as HTMLInputElement).disabled);
    expect(await page.evaluate(()=>document.activeElement?.id)).toBe("view");
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  } finally {await browser.close();await closeStaticSite(server);}
},60000);

test("refinement does not pull focus away from a different control",async()=>{
  const input=Buffer.from(duplicateSlab(await Bun.file(fixture).text()));
  const {server,origin}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try {
    const page=await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"two-slabs.ifc",mimeType:"application/x-ifc",buffer:input});
    const refine=page.locator("#refine-openings");
    await refine.waitFor({state:"visible"});
    await refine.focus();
    await page.keyboard.press("Enter");
    await page.locator("#cancel").waitFor({state:"visible"});
    await page.locator("#view").focus();
    await page.waitForFunction(()=>!(document.querySelector("#file") as HTMLInputElement).disabled);
    expect(await refine.isEnabled()).toBe(true);
    expect(await page.evaluate(()=>document.activeElement?.id)).toBe("view");
  } finally {await browser.close();await closeStaticSite(server);}
},60000);
