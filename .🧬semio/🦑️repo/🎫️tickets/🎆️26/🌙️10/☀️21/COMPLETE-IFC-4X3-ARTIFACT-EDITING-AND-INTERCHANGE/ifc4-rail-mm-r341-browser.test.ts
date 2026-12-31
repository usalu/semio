/** 📐 Proves the combined R341 browser transaction for native millimetre walls. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
const pin=process.env.IFC_POC_TEST_MANIFEST??"c78033f1f7d46b389f4e0fba395e6be1b5a919cfdd2749720073b185a15f73b5";
const quantities=[[625,8000,"mm"],[626,300,"mm"],[627,2800,"mm"],[628,2.4,"m²"],[629,22.4,"m²"],[630,22.4,"m²"],[631,6.72,"m³"],[632,6.72,"m³"]] as const;
async function checkQuantities(page:Page,edited:boolean){
 const selector=page.locator("#property-selector");if(!await selector.locator("option[value='o:634:633:625']").count())await page.locator("#inspect-properties").click();
 for(const [id,value,unit] of quantities){
  await selector.selectOption("o:634:633:"+id);const field=page.locator("#property-value");await field.waitFor({state:"visible"});
  const expected=edited?({627:3500,629:28,630:28,631:8.4,632:8.4} as Record<number,number>)[id]??value:value;
  expect(Number((await field.inputValue()).replace(",","."))).toBe(expected);
  expect(await field.evaluate(node=>(node as HTMLInputElement).readOnly)).toBe(true);
  expect((await page.locator("#property-type").textContent())?.endsWith(": "+unit)).toBe(true);
 }
}
test("localized millimetre edit, exact native export and draft history",async()=>{
 expect((await inventory()).sha256).toBe(pin);
 const {before,after}=await buildRailMmFixture(),{origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});page.setDefaultTimeout(10000);const errors:string[]=[];page.on("pageerror",error=>errors.push(error.message));
  await page.goto(origin);await page.locator("#language").selectOption("de");await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles({name:"rail-mm.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(before)});
  await page.locator("#entity-search:enabled").waitFor();await selectProduct(page,219);
  const load=page.locator("#selected-preview");if(await load.isVisible()){await load.click();await page.locator("#focus-selection:enabled").waitFor()}
  await checkQuantities(page,false);
  const depth=page.getByLabel("Extrusionstiefe (mm)"),apply=page.getByRole("button",{name:"Tiefe übernehmen"});
  await depth.fill("3500,");expect(await apply.isDisabled()).toBe(true);
  await page.getByRole("button",{name:"Tiefe ablesen"}).click();
  await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusionstiefe: 2800. mm").catch(async cause=>{throw Error("Depth reading: "+await page.locator("#ifc-column-depth-inspection").textContent(),{cause})});
  expect(await depth.getAttribute("aria-describedby")).toBe("ifc-depth-quantity-note");expect(await page.locator("#ifc-depth-quantity-note").isVisible()).toBe(true);
  const view=page.locator("#view"),raster=await view.screenshot();await depth.press("Enter");await page.locator("#undo:enabled").waitFor();
  const actual=await exactExport(page);expect(actual.toString()).toBe(after);if(pin==="c78033f1f7d46b389f4e0fba395e6be1b5a919cfdd2749720073b185a15f73b5")await Bun.write(resolve(import.meta.dirname,"🗑️generated/r341-mm-chromium.ifc"),actual);
  expect(await view.screenshot()).not.toEqual(raster);await checkQuantities(page,true);
  await page.locator("#undo").click();await page.locator("#redo:enabled").waitFor();expect((await exactExport(page)).toString()).toBe(before);await checkQuantities(page,false);
  await page.locator("#redo").click();await page.locator("#undo:enabled").waitFor();expect((await exactExport(page)).toString()).toBe(after);
  await page.locator("#language").selectOption("en");await page.locator("#draft-save").click();await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  await page.reload();await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();await restoreProbeDraft(page);
  expect((await exactExport(page)).toString()).toBe(after);await page.locator("#undo").click();await page.locator("#redo:enabled").waitFor();expect((await exactExport(page)).toString()).toBe(before);
  await page.locator("#redo").click();await page.locator("#undo:enabled").waitFor();expect((await exactExport(page)).toString()).toBe(after);expect(errors).toEqual([]);
 }finally{await browser.close();await closeStaticSite(server)}
},120000);
