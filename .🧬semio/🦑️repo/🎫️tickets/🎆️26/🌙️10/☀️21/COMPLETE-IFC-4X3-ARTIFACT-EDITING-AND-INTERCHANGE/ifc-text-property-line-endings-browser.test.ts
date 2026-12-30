/** 🧾 Keeps original IFC line endings when the browser text-area value is unchanged. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { makeRatioFixture } from "./ifc-ratio-property-fixture.ts";
import vector from "./ifc-text-property-line-endings-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("an unchanged normalized textarea preserves native IFC text",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const original=Buffer.from((await makeRatioFixture()).replace("IFCRATIOMEASURE(12.5)",vector.token));
    await page.locator("#file").setInputFiles({name:"line-endings.ifc",mimeType:"application/x-ifc",buffer:original});
    await page.locator("#entity").selectOption("16").catch(async cause=>{throw Error("IFC load status: "+await page.locator("#status").textContent(),{cause});});
    await page.locator("#inspect-properties").click();
    const selector=page.locator("#property-selector"), property=page.locator("#property-value");
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    await selector.selectOption("9910");
    expect(await property.inputValue()).toBe(vector.display);
    await selector.selectOption("9911");
    expect(await page.locator("#diagnostic-navigation-confirm").isVisible()).toBe(false);
    expect(await selector.inputValue()).toBe("9911");
    await selector.selectOption("9910");
    await page.locator("#property-apply").click();
    expect(await save()).toEqual(original);
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    await property.fill(vector.edited);
    await page.locator("#property-apply").click();
    const edited=await save();
    expect(edited).not.toEqual(original);
    expect(edited.toString()).toContain("Edited");
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    expect(await property.inputValue()).toBe(vector.display);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
