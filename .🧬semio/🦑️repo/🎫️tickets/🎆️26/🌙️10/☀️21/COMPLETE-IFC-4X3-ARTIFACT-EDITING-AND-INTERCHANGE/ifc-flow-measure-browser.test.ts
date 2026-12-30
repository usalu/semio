/** 🌡️ Exercises native air-flow editing in the compiled browser package. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import vectors from "./ifc-flow-measure-cases.json";
import { expectedFlowSource,makeFlowFixture } from "./ifc-flow-measure-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("native air-flow rates use explicit and project derived units and export exact source",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=await makeFlowFixture();
    await page.locator("#file").setInputFiles({name:"flow.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    const selector=page.locator("#property-selector"),value=page.locator("#property-number"),apply=page.locator("#property-apply"),type=page.locator("#property-type");
    for(const row of vectors.rows){
      await selector.selectOption(String(row.id),{timeout:2000});
      expect(await value.inputValue()).toBe(String(Number(row.before)));
      expect(await type.textContent()).toContain(vectors.unitLabel);
      await value.fill(row.input);
      await apply.click();
      await page.waitForFunction(value=>document.querySelector<HTMLInputElement>("#property-number")?.value===value,String(Number(row.after)));
    }
    const downloaded=page.waitForEvent("download");
    await page.locator("#export").click();
    expect(await readFile(await (await downloaded).path())).toEqual(Buffer.from(expectedFlowSource(source)));
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
