/** 🧪 Verifies that changing the editor language keeps the current IFC inspector drafts. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("language change relabels wall inspector and keeps drafts without publishing an edit",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    const language=page.locator("#language");
    await language.selectOption("en");
    await page.getByRole("button",{name:"Open sample wall"}).click();
    await page.locator("#entity").selectOption("16");
    await page.getByRole("button",{name:"Inspect geometry"}).click();
    const depth=page.locator("#extrusion-depth");
    const x=page.locator("#placement-x");
    const rotation=page.locator("#rotation-degrees");
    const initial=page.waitForEvent("download");
    await page.getByRole("button",{name:"Export IFC",exact:true}).click();
    const original=await readFile(await (await initial).path());
    await depth.fill("4.25");
    await x.fill("2.75");
    await rotation.fill("37");
    await language.selectOption("de");
    expect(await page.getByRole("spinbutton",{name:"Extrusionstiefe (Modelleinheiten)"}).inputValue()).toBe("4.25");
    expect(await x.inputValue()).toBe("2.75");
    expect(await rotation.inputValue()).toBe("37");
    await depth.fill("");
    await depth.pressSequentially("4e");
    expect(await depth.evaluate((input:HTMLInputElement)=>input.validity.badInput)).toBe(true);
    await language.selectOption("en");
    expect(await depth.evaluate((input:HTMLInputElement)=>input.validity.badInput)).toBe(true);
    await depth.pressSequentially("1");
    expect(await depth.inputValue()).toBe("4e1");
    expect(await x.inputValue()).toBe("2.75");
    expect(await rotation.inputValue()).toBe("37");
    const exported=page.waitForEvent("download");
    await page.getByRole("button",{name:"Export IFC",exact:true}).click();
    expect((await readFile(await (await exported).path())).equals(original)).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);

test("language change preserves the selected custom property and its unsubmitted value",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage();
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.getByRole("button",{name:"Open sample wall"}).click();
    await page.locator("#entity").selectOption("16");
    const selector=page.locator("#property-selector");
    const type=page.locator("#create-property-type");
    await page.locator("#create-property summary").click();
    for (const [label,kind,value] of [["Notes","IFCLABEL","A1"],["Tolerance","IFCREAL","1.25"]] as const) {
      await page.locator("#create-property-set").fill("Inspection");
      await page.locator("#create-property-name").fill(label);
      await type.selectOption(kind);
      await page.locator("#create-property-value").fill(value);
      await page.locator("#create-property-apply").click();
      await page.waitForFunction(label=>[...document.querySelectorAll("#property-selector option")].some(option=>option.textContent?.endsWith(label)),label);
    }
    await selector.selectOption({label:"Inspection · Tolerance"});
    const number=page.locator("#property-number");
    await number.fill("2.875");
    const option=await selector.inputValue();
    await page.locator("#language").selectOption("de");
    expect(await selector.inputValue()).toBe(option);
    expect(await selector.locator("option:checked").textContent()).toBe("Inspection · Tolerance");
    expect(await number.inputValue()).toBe("2.875");
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);

test("language change preserves an authorized earlier-edition property draft",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    const language=page.locator("#language");
    await language.selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=(await makeFixture("IFC4")).replace("IFCLABEL('Reference A')","IFCINTEGER(7)");
    await page.locator("#file").setInputFiles({name:"locale-ifc4.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(source)});
    await page.getByRole("heading",{name:"IFC4",exact:true}).waitFor().catch(async error=>{throw new Error((await page.locator("#status").textContent())??"",{cause:error});});
    await page.locator("#entity").selectOption("30");
    await page.getByRole("button",{name:"Inspect properties"}).click();
    await page.getByRole("button",{name:"Check editing"}).click();
    const number=page.locator("#property-number");
    await page.waitForFunction(()=>{const input=document.querySelector<HTMLInputElement>("#property-number");return input&&!input.readOnly&&input.value==="7";});
    await number.fill("-");
    await language.selectOption("de");
    expect(await number.inputValue()).toBe("-");
    await number.pressSequentially("4");
    expect(await number.inputValue()).toBe("-4");
    const exported=page.waitForEvent("download");
    await page.locator("#export").click();
    expect((await readFile(await (await exported).path())).equals(Buffer.from(source))).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
