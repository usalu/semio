import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("equivalent integer property apply clears draft without creating history",async()=>{expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);const {server,origin}=await serveStaticSite(dir),browser=await chromium.launch();try{const page=await browser.newPage({viewport:{width:390,height:844},acceptDownloads:true});page.setDefaultTimeout(15000);await page.goto(origin);await page.locator("#language").selectOption("de");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#sample").click();const entity=page.locator("#entity"),dialog=page.locator("#diagnostic-navigation-confirm");await entity.selectOption("16");await page.locator("#create-property summary").click();await page.locator("#create-property-set").fill("Inspection");await page.locator("#create-property-name").fill("Count");await page.locator("#create-property-type").selectOption("IFCINTEGER");await page.locator("#create-property-value").fill("7");await page.locator("#create-property-apply").click();const value=page.locator("#property-number"),apply=page.locator("#property-apply");await value.waitFor({state:"visible"});expect(await value.inputValue()).toBe("7");const save=async()=>{const [d]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile(await d.path())},created=await save();await value.fill("007");await apply.click();await page.waitForFunction(()=>!(document.querySelector("#property-apply") as HTMLButtonElement).disabled);console.log(JSON.stringify({remaining:await value.inputValue()}));expect(await value.inputValue()).toBe("7");expect(await save()).toEqual(created);await entity.selectOption("8");expect(await dialog.isVisible()).toBe(false);expect(await entity.inputValue()).toBe("8");await page.locator("#undo").click();await page.waitForFunction(()=>!(document.querySelector("#redo") as HTMLButtonElement).disabled);expect(await save()).toEqual(await readFile(join(dir,"wall.ifc")));}finally{await browser.close();await closeStaticSite(server)}},60000);


test("German real no-op and subsequent newer draft",async()=>{
  expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
  const {server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
  try {
    const page=await browser.newPage({viewport:{width:390,height:844},acceptDownloads:true}); page.setDefaultTimeout(15000);
    await page.goto(origin); await page.locator("#language").selectOption("de"); await page.locator("#editor").waitFor({state:"visible"}); await page.locator("#sample").click();
    const entity=page.locator("#entity"),value=page.locator("#property-number"),apply=page.locator("#property-apply"),dialog=page.locator("#diagnostic-navigation-confirm");
    await entity.selectOption("16"); await page.locator("#create-property summary").click();
    await page.locator("#create-property-set").fill("Inspection"); await page.locator("#create-property-name").fill("Ratio"); await page.locator("#create-property-type").selectOption("IFCREAL"); await page.locator("#create-property-value").fill("1,25"); await page.locator("#create-property-apply").click();
    await value.waitFor({state:"visible"}); const original=await value.inputValue(); await value.fill("1,250"); await apply.click(); await page.waitForFunction(()=>!(document.querySelector("#property-apply") as HTMLButtonElement).disabled); expect(await value.inputValue()).toBe(original);
    await value.fill("1,250"); await value.evaluate((element:HTMLInputElement)=>{element.form!.requestSubmit();element.value="1,5";element.dispatchEvent(new Event("input",{bubbles:true}));});
    await page.waitForFunction(()=>!(document.querySelector("#property-apply") as HTMLButtonElement).disabled); expect(await value.inputValue()).toBe("1,5"); await entity.selectOption("8"); expect(await dialog.isVisible()).toBe(true);
  } finally {await browser.close(); await closeStaticSite(server);}
},60000);
