/** ⚖️ Edits mass and time through the native IFC4.3 browser inspector. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import vectors from "./ifc-measure-property-cases.json";
import {makeMeasureFixture} from "./ifc-measure-property-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("native mass and time retain their units and types through edit, history and export",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=await makeMeasureFixture();
    await page.locator("#file").setInputFiles({name:"measures.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(source)});
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.locator("#entity").selectOption(vectors.product);
    await page.locator("#inspect-properties").click();
    const selector=page.locator("#property-selector"),value=page.locator("#property-number"),apply=page.locator("#property-apply");
    for(const row of vectors.properties){
      await selector.selectOption(row.id);
      expect(await value.inputValue()).toBe(row.before);
      expect(await page.locator("#property-type").textContent()).toContain(row.unit);
      await value.fill(row.after);
      await apply.click();
    }
    await page.locator("#undo").click();
    const time=vectors.properties.at(-1)!;
    await page.waitForFunction(value=>document.querySelector<HTMLInputElement>("#property-number")?.value===value,time.before);
    await page.locator("#redo").click();
    await page.waitForFunction(value=>document.querySelector<HTMLInputElement>("#property-number")?.value===value,time.after);
    await selector.selectOption("9915");
    expect(await value.evaluate((input:HTMLInputElement)=>input.readOnly)).toBe(true);
    expect(await apply.isDisabled()).toBe(true);
    const downloaded=page.waitForEvent("download");
    await page.locator("#export").click();
    const output=await readFile(await (await downloaded).path(),"utf8");
    for(const row of vectors.properties){
      const record=output.split("\n").find(line=>line.startsWith("#"+row.id+"="));
      expect(record).toContain(row.type+"("+row.after+")");
    }
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
