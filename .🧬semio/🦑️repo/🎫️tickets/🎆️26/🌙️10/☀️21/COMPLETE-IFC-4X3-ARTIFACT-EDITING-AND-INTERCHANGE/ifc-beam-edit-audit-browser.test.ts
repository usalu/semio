/** 🧭 Checks the existing generic beam edits after reopening a rotated-storey IFC. */
import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname,"🗑️generated/ifc-prototype"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("reopened beam length, parent placement, unavailable duplication and reversible deletion",async()=>{
  const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
  try {const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);const fixture=await readFile(process.env.IFC_BEAM_CAPTURE ?? join(import.meta.dirname,"🗑️generated/ifc-beam-authored.ifc"));
    const save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};
    await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#new-edition").selectOption("IFC4X3_ADD2");await page.locator("#new-document").click();await page.locator("#file").setInputFiles({name:"beam.ifc",mimeType:"application/x-ifc",buffer:fixture});
    await page.locator('#entity option[value="41"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("41");await page.locator("#inspect-geometry").click();await page.locator("#extrusion-form").waitFor({state:"visible"});
    expect(await page.locator("#extrusion-depth").inputValue()).toBe("4");expect(await page.locator("#placement-x").inputValue()).toBe("-1");expect(await page.locator("#placement-z").inputValue()).toBe("0.3");expect(await page.locator("#duplicate-wall").isHidden()).toBe(true);
    await page.locator("#extrusion-depth").fill("5");await page.locator("#extrusion-apply").click();await page.locator("#inspect-geometry").click();await page.locator("#placement-form").waitFor({state:"visible"});await page.locator("#placement-x").fill("-0.5");await page.locator("#placement-apply").click();const edited=await save();await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname,"🗑️generated"),"ifc-beam-edit-browser.ifc"),edited);
    await page.locator("#undo").click();await page.locator("#undo").click();expect(await save()).toEqual(fixture);await page.locator("#redo").click();await page.locator("#redo").click();expect(await save()).toEqual(edited);
    await page.locator("#delete-occurrence summary").click();await page.locator("#delete-occurrence-apply").click();expect((await save()).toString()).not.toContain("=IFCBEAM(");await page.locator("#undo").click();expect(await save()).toEqual(edited);
  }finally{await browser.close();await closeStaticSite(server);}
},35000);
