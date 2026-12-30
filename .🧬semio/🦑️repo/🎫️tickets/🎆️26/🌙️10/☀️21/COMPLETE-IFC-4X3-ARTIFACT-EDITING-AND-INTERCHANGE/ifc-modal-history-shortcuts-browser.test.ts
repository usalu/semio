/** ⌨️ Verifies document shortcuts cannot mutate an IFC model during its modal decision. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR??".");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("replacement decision keeps native document history inert until the dialog closes",async()=>{
  expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    const name=page.locator("#name"),undo=page.locator("#undo"),redo=page.locator("#redo");
    const save=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const original=await save();
    await name.fill("Modal workflow wall");
    await page.locator("#apply").click();
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#undo")?.disabled);
    const edited=await save();
    expect(edited).not.toEqual(original);
    await page.locator("#new-edition").selectOption("IFC4X3_ADD2");
    await page.locator("#new-document").click();
    const modal=page.locator("#replace-model");
    await modal.waitFor({state:"visible"});
    expect(await page.evaluate(()=>document.activeElement?.closest("dialog")?.id)).toBe("replace-model");
    await page.keyboard.press("Control+Z");
    expect(await modal.isVisible()).toBe(true);
    await page.locator("#replace-model-keep").click();
    expect(await save()).toEqual(edited);
    expect(await undo.isEnabled()).toBe(true);
    expect(await redo.isDisabled()).toBe(true);
    await page.locator("#view").focus();
    await page.keyboard.press("Control+Z");
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#redo")?.disabled);
    expect(await save()).toEqual(original);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
