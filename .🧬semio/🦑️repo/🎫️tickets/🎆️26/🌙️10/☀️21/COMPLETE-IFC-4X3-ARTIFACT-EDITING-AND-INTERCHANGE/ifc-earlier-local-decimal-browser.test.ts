import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const directory=process.env.IFC_POC_TEST_DIR!,pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("a German Count draft retains its decimal comma through a language change",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity").selectOption("658947");
    await page.locator("#inspect-properties").click();
    await page.locator("#property-selector").selectOption("o:659434:659396:659392");
    await page.locator("#earlier-property-check").click();
    const apply=page.locator("#property-apply"),number=page.locator("#property-number");
    await page.locator("#property-apply:enabled").waitFor();
    await number.fill("-2,50");
    await page.locator("#language").selectOption("en");
    expect(await number.inputValue()).toBe("-2,50");
    await apply.click();
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#undo")?.disabled,undefined,{timeout:5000});
    const source=await readFile(fixture);
    const expected=Buffer.from(source.toString().replace(/^#659392=.*$/mu,row=>row.replace("IFCCOUNTMEASURE(3.)","IFCCOUNTMEASURE(-25.E-1)")));
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(expected);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    await page.locator("#inspect-properties").click();
    await page.locator("#property-selector").selectOption("o:659434:659396:659392");
    await page.locator("#earlier-property-check").click();
    await page.locator("#property-apply:enabled").waitFor();
    await number.fill("-2,50");
    await apply.click();
    await page.locator("#property-status").waitFor();
    await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("invalid"),undefined,{timeout:5000});
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    expect(await page.locator("#redo").isEnabled()).toBe(true);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
