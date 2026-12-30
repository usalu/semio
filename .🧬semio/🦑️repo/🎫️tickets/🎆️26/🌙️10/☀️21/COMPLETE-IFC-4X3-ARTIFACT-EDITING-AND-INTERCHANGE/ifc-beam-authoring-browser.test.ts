/** 🏗️ Creates and exports a rectangular beam in a rotated storey. */
import {expect,test} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname,"🗑️generated/ifc-prototype"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("keyboard beam authoring, bilingual form, export and history",async()=>{
  const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
  try {const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(7500);
    const save=async()=>{const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);};
    const fixture=await readFile(join(import.meta.dirname,"ifc-prism-rotated-storey.ifc"));await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#new-edition").selectOption("IFC4X3_ADD2");await page.locator("#new-document").click();await page.locator("#file").setInputFiles({name:"rotated.ifc",mimeType:"application/x-ifc",buffer:fixture});
    await page.locator("#document-filename").getByText("rotated.ifc", { exact: true }).waitFor();
    const form=page.locator("#wall-authoring");
    await form.locator("summary").click();
    const kind=page.getByLabel("Element type");
    await page.locator("#prism-kind:enabled").waitFor();
    await kind.press("b");
    expect(await kind.inputValue()).toBe("beam");
    expect(await page.getByText("The beam runs along storey X, with its bottom at the storey elevation.").isVisible()).toBe(true);
    for(const [field,value] of Object.entries({name:"Beam",length:4,thickness:0.4,height:0.6,x:1,y:2}))await page.locator("#wall-"+field).fill(String(value));
    await page.locator("#language").selectOption("de");expect(await page.getByLabel("Querschnittsbreite (m)").inputValue()).toBe("0.4");await page.getByRole("button",{name:"Träger erstellen",exact:true}).click();
    const after=await save();expect(after.toString()).toContain("=IFCBEAM(");await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname,"🗑️generated"),"ifc-beam-browser.ifc"),after);
    await page.locator("#undo").click();expect(await save()).toEqual(fixture);await page.locator("#redo").click();expect(await save()).toEqual(after);
    await page.locator("#file").setInputFiles({name:"beam.ifc",mimeType:"application/x-ifc",buffer:after});await page.locator('#entity option').filter({hasText:"IFCBEAM"}).waitFor({state:"attached"});
  }finally{await browser.close();await closeStaticSite(server);}
},35000);
