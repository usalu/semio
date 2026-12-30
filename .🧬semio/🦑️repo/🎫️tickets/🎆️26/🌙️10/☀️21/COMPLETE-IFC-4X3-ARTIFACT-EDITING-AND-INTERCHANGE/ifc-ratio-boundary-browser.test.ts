/** 📌 Exercises the exact normalized ratio limit through the real browser form. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { makeRatioFixture } from "./ifc-ratio-property-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("a ratio just above one cannot round into a valid browser edit",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=await makeRatioFixture();
    await page.locator("#file").setInputFiles({name:"ratio-boundary.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    await page.locator("#property-selector").selectOption("9912");
    const number=page.locator("#property-number"),apply=page.locator("#property-apply"),status=page.locator("#status");
    await number.fill("1,000000000000000000001");
    await apply.click();
    await status.getByText("Das Verhältnis muss zwischen null und eins liegen.",{exact:false}).waitFor({timeout:1500});
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    await number.fill("1,000000000000000000000");
    await apply.click();
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#undo")?.disabled);
    const download=page.waitForEvent("download");
    await page.locator("#export").click();
    const expected=source.replace("IFCNORMALISEDRATIOMEASURE(0.5)","IFCNORMALISEDRATIOMEASURE(1.)");
    expect(await readFile(await (await download).path())).toEqual(Buffer.from(expected));
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
