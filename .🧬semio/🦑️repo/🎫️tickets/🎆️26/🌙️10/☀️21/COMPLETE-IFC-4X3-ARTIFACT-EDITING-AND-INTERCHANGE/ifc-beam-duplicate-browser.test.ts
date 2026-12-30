/** 🧬 Duplicates and independently edits a reopened beam. */
import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname,"🗑️generated/ifc-prototype"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("duplicate rotated beam with independent geometry and reversible history",async()=>{
  const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
  try {const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);const fixture=await readFile(process.env.IFC_BEAM_CAPTURE ?? join(import.meta.dirname,"🗑️generated/ifc-beam-authored.ifc"));
    const save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};
    await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#new-edition").selectOption("IFC4X3_ADD2");await page.locator("#new-document").click();await page.locator("#file").setInputFiles({name:"beam.ifc",mimeType:"application/x-ifc",buffer:fixture});await page.locator('#entity option[value="41"]').waitFor({state:"attached"});await page.locator("#entity").selectOption("41");
    await page.getByText("Duplicate beam",{exact:true}).first().click();await page.locator("#duplicate-wall-x").fill("1");await page.locator("#duplicate-wall-y").fill("2");await page.getByRole("button",{name:"Duplicate beam",exact:true}).click();const copied=await save(),ids=[...copied.toString().matchAll(/^#(\d+)=IFCBEAM\(/gm)].map(x=>x[1]);expect(ids).toHaveLength(2);const copy=ids.find(x=>x!=="41")!;expect(await page.locator("#entity").inputValue()).toBe(copy);
    await page.locator("#undo").click();expect(await save()).toEqual(fixture);await page.locator("#redo").click();expect(await save()).toEqual(copied);await page.locator("#entity").selectOption(copy);await page.locator("#inspect-geometry").click();await page.locator("#extrusion-form").waitFor({state:"visible"});await page.locator("#extrusion-depth").fill("5");await page.locator("#extrusion-apply").click();await page.locator("#inspect-geometry").click();await page.locator("#placement-form").waitFor({state:"visible"});await page.locator("#placement-x").fill("0.5");await page.locator("#placement-apply").click();const edited=await save();await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname,"🗑️generated"),"ifc-beam-duplicate-browser.ifc"),edited);
    await page.locator("#language").selectOption("de");expect(await page.getByText("Träger duplizieren",{exact:true}).first().isVisible()).toBe(true);await page.locator("#file").setInputFiles({name:"beams.ifc",mimeType:"application/x-ifc",buffer:edited});await page.locator(`#entity option[value="${copy}"]`).waitFor({state:"attached"});
  }finally{await browser.close();await closeStaticSite(server);}
},35000);
