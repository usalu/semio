/** 🌐 Verifies German ratio entry, validation, history and source-preserving download. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import vectors from "./ifc-ratio-property-cases.json";
import { expectedRatioSource,makeRatioFixture } from "./ifc-ratio-property-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("native ratio domains survive localized edits, history and exact source export",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=await makeRatioFixture();
    await page.locator("#file").setInputFiles({name:"ratios.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption(vectors.product);
    await page.locator("#inspect-properties").click();
    const selector=page.locator("#property-selector"),value=page.locator("#property-number"),apply=page.locator("#property-apply");
    for(const row of vectors.rows){
      await selector.selectOption(row.id);
      expect(await value.inputValue()).toBe(row.before);
      const invalid = row.rejected[0];
      if (invalid !== undefined) {
        await value.fill(invalid);
        await apply.click();
        const reason=row.type==="IFCPOSITIVERATIOMEASURE" ? "Das Verhältnis muss größer als null sein." : "Das Verhältnis muss zwischen null und eins liegen.";
        await page.getByText(reason,{exact:false}).waitFor();
      }
      await value.fill(row.input);
      await apply.click();
      await page.waitForFunction(value=>document.querySelector<HTMLInputElement>("#property-number")?.value===value,String(Number(row.after)));
    }
    const positive=vectors.rows.at(-1)!;
    await page.locator("#undo").click();
    await page.waitForFunction(value=>document.querySelector<HTMLInputElement>("#property-number")?.value===value,positive.before);
    await page.locator("#redo").click();
    await page.waitForFunction(value=>document.querySelector<HTMLInputElement>("#property-number")?.value===value,String(Number(positive.after)));
    const downloaded=page.waitForEvent("download");
    await page.locator("#export").click();
    expect(await readFile(await (await downloaded).path())).toEqual(Buffer.from(expectedRatioSource(source)));
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
