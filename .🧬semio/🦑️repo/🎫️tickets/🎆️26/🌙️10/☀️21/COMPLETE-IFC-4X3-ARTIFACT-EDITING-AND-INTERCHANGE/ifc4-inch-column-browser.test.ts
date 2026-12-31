/** 📐 Verifies verified inch input and the complete native IFC column editing journey. */
import {expect, test} from "bun:test";
import {basename, resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";
import cases from "./IFC4-INCH-COLUMN-CASE.json";

const depthValueSelector="#ifc-column-depth-inspection";
async function inspectDepth(page:Page,english:boolean,display:string){
  await page.getByRole("button",{name:english?"Read depth":"Tiefe ablesen"}).click();
  await page.waitForFunction(([selector,text])=>document.querySelector(selector)?.textContent===text,
    [depthValueSelector,(english?"Extrusion depth: ":"Extrusionstiefe: ")+display+" in"]);
}

test("the verified inch column keeps exact source bytes through native editing and draft resume",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const {before,after}=inchColumnFixture();
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    const errors:string[]=[];
    page.on("pageerror",error=>errors.push(error.message));
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"inch-column.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(before)});
    await page.locator("#entity-search:enabled").waitFor();
    await selectProduct(page,cases.product);
    const load=page.locator("#selected-preview");
    if(await load.isVisible()){
      await load.click();
      await page.locator("#focus-selection:enabled").waitFor();
    }
    const input=page.locator("#ifc-column-depth"),apply=page.getByRole("button",{name:"Tiefe übernehmen"});
    await input.fill("144,");
    expect(await apply.isDisabled()).toBe(true);
    expect(await input.getAttribute("aria-describedby")).toBe("ifc-column-unit-note");
    await inspectDepth(page,false,cases.depthBefore);
    expect(await input.inputValue()).toBe("144,");
    expect(await page.getByLabel("Extrusionstiefe (in)").count()).toBe(1);
    await page.locator("#ifc-column-depth-apply:enabled").waitFor();
    expect(await apply.isEnabled()).toBe(true);
    const view=page.locator("#view"),frame=await view.screenshot();
    await input.press("Enter");
    await page.locator("#undo:enabled").waitFor();
    await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
    expect(await view.screenshot()).not.toEqual(frame);
    const native=await exactExport(page);
    expect(native.toString()).toBe(after);
    const capture=process.env.IFC_INCH_COLUMN_CAPTURE;
    if(capture){
      expect(basename(capture)).toBe(capture);
      await Bun.write(resolve(import.meta.dirname,"🗑️generated",capture),native);
    }
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    await page.locator("#redo").click();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(after);
    await page.locator("#language").selectOption("en");
    await page.locator("#draft-save").click();
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.reload();
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await restoreProbeDraft(page);
    expect((await exactExport(page)).toString()).toBe(after);
    await selectProduct(page,cases.product);
    await inspectDepth(page,true,cases.depthAfter);
    expect(await page.getByLabel("Extrusion depth (in)").count()).toBe(1);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    expect(errors).toEqual([]);
  }finally{
    await browser.close();
    await closeStaticSite(server);
  }
},90000);
