/** 🎛️ Verifies meaningfully unchanged IFC geometry input leaves no draft. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {wallDimensionsSeed} from "./ifc-wall-dimensions-seed.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR??".");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("equivalent rectangular and placement spellings leave no navigation draft or IFC history",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
  const input=await wallDimensionsSeed();
  const {server,origin}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try {
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"wall.ifc",mimeType:"application/x-ifc",buffer:input});
    const selected=page.locator("#entity"),confirmation=page.locator("#diagnostic-navigation-confirm");
    await selected.locator('option[value="21"]').waitFor({state:"attached"});
    const other=await selected.evaluate((select:HTMLSelectElement)=>Array.from(select.options).find(option=>option.value&&option.value!=="21"&&!option.disabled)?.value??"");
    expect(other).not.toBe("");
    for(const [field,apply,numeric,lexical] of [["#beam-section-width","#extrusion-apply","4","4.00"],["#placement-x","#placement-apply","0","0.00"]] as const){
      await selected.selectOption("21");
      await page.locator("#inspect-geometry").click();
      const control=page.locator(field);
      await control.waitFor({state:"visible"});
      expect(await control.inputValue()).toBe(numeric);
      await control.fill(lexical);
      await page.locator(apply).click();
      await page.waitForFunction(()=>!(document.querySelector("#file") as HTMLInputElement).disabled);
      expect(await page.locator("#undo").isDisabled()).toBe(true);
      await selected.selectOption(other);
      expect(await confirmation.isVisible()).toBe(false);
      expect(await selected.inputValue()).toBe(other);
    }
    await selected.selectOption("21");
    await page.locator("#inspect-geometry").click();
    await page.locator("#beam-section-width").fill("4.1");
    await selected.selectOption(other);
    expect(await confirmation.isVisible()).toBe(true);
    await page.locator("#diagnostic-navigation-keep").click();
    expect(await selected.inputValue()).toBe("21");
    await page.locator("#beam-section-width").fill("");
    await selected.selectOption(other);
    expect(await confirmation.isVisible()).toBe(true);
    await page.locator("#diagnostic-navigation-keep").click();
    await confirmation.waitFor({state:"hidden"});
    expect(await selected.inputValue()).toBe("21");
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await download.path())).toEqual(input);
  } finally {await browser.close();await closeStaticSite(server);}
},60000);
