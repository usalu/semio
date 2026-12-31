/** 🧱 Verifies native inch wall editing through viewport, quantity review, export and history. */
import {expect, test} from "bun:test";
import {basename,resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {buildRailInchFixture} from "./ifc4-rail-inch-fixture.ts";
import cases from "./IFC4-INCH-WALL-CASE.json";

const readDepth=(page:Page,value:string)=>page.waitForFunction(text=>
  document.querySelector("#ifc-column-depth-inspection")?.textContent===text,"Extrusionstiefe: "+value+" in");
async function quantities(page:Page,edited:boolean){
  const selector=page.locator("#property-selector");
  if(!await selector.locator("option[value='o:634:633:627']").count())await page.locator("#inspect-properties").click();
  const values=edited?[96,12,144,0.74322432,8.91869184,8.91869184,2.718417272832,2.718417272832]:
    [96,12,120,0.74322432,7.4322432,7.4322432,2.26534772736,2.26534772736];
  for(const [index,id] of cases.quantityIds.entries()){
    await selector.selectOption("o:634:633:"+id);
    const field=page.locator("#property-value");
    expect(await field.evaluate(node=>(node as HTMLInputElement).readOnly)).toBe(true);
    expect(Number((await field.inputValue()).replace(",","."))).toBe(values[index]);
    const unit=index<3?"in":index<6?"m²":"m³";
    expect((await page.locator("#property-type").textContent())?.endsWith(": "+unit)).toBe(true);
  }
}

test("inch wall publishes a verified depth and five exact dependent tokens",async()=>{
  const manifest=process.env.IFC_POC_TEST_MANIFEST;
  if(manifest)expect((await inventory()).sha256).toBe(manifest);
  const {before,after}=await buildRailInchFixture();
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(12000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"inch-wall.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(before)});
    await selectProduct(page,cases.product);
    const extra=page.locator("#selected-preview");
    if(await extra.isVisible()){await extra.click();await page.locator("#focus-selection:enabled").waitFor();}
    await page.locator("#ifc-column-depth").fill("144,");
    expect(await page.locator("#ifc-column-depth-apply").isDisabled()).toBe(true);
    await page.getByRole("button",{name:"Tiefe ablesen"}).click();
    await readDepth(page,"120.");
    const depth=page.getByLabel("Extrusionstiefe (in)");
    expect(await depth.inputValue()).toBe("144,");
    await quantities(page,false);
    const frame=await page.locator("#view").screenshot();
    await depth.press("Enter");
    await page.locator("#undo:enabled").waitFor();
    await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
    expect(await page.locator("#view").screenshot()).not.toEqual(frame);
    const edited=await exactExport(page);
    expect(edited.toString()).toBe(after);
    const capture=process.env.IFC_WALL_INCH_CAPTURE;
    if(capture){
      expect(basename(capture)).toBe(capture);
      await Bun.write(resolve(import.meta.dirname,"🗑️generated",capture),edited);
    }
    await quantities(page,true);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    await page.locator("#redo").click();
    await page.locator("#redo:disabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(after);
  }finally{await browser.close();await closeStaticSite(server);}
},90000);
