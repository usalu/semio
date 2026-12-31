/** 📐 Verifies four-role IFC4 column publication and fail-closed attached quantities. */
import {expect, test} from "bun:test";
import {basename,resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";
import {original} from "./ifc4-depth-proof.ts";
import cases from "./IFC4-COLUMN-QTO-CASE.json";

async function open(page:Page,origin:string,source:string){
  page.setDefaultTimeout(15000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles({name:"column-quantities.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
  await selectProduct(page,512);
  const preview=page.locator("#selected-preview");
  if(await preview.isVisible()){await preview.click();await page.locator("#focus-selection:enabled").waitFor();}
}

async function assertQuantities(page:Page,unit:"inches"|"metres",edited:boolean){
  const values=cases[unit],selector=page.locator("#property-selector"),first="o:1043:1042:1038";
  if(!await selector.locator("option[value='"+first+"']").count())await page.getByRole("button",{name:"Inspect properties"}).click();
  const want=[edited?values.lengthAfter:values.lengthBefore,values.cross,edited?values.volumeAfter:values.volumeBefore,edited?values.volumeAfter:values.volumeBefore];
  for(const [index,id] of [1038,1039,1040,1041].entries()){
    await selector.selectOption("o:1043:1042:"+id);
    const field=page.locator("#property-value");
    expect(Number(await field.inputValue())).toBe(Number(want[index]));
    expect(await field.evaluate(node=>(node as HTMLTextAreaElement).readOnly)).toBe(true);
    const suffix=[unit==="inches"?"in":"m","m²","m³","m³"][index];
    expect((await page.locator("#property-type").textContent())?.endsWith(": "+suffix)).toBe(true);
  }
}

test("source-fenced column depth edits three dependent native quantities together",async()=>{
  const manifest=process.env.IFC_POC_TEST_MANIFEST;
  if(manifest)expect((await inventory()).sha256).toBe(manifest);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    for(const unit of ["inches","metres"] as const){
      const {before,after}=columnQtoFixture(unit),values=cases[unit],symbol=unit==="inches"?"in":"m";
      const page=await browser.newPage({acceptDownloads:true});
      await open(page,origin,before);
      const input=page.locator("#ifc-column-depth"),apply=page.getByRole("button",{name:"Apply depth"});
      await input.fill(values.lengthAfter);
      expect(await apply.isDisabled()).toBe(true);
      await page.getByRole("button",{name:"Read depth"}).click();
      await page.waitForFunction(text=>document.querySelector("#ifc-column-depth-inspection")?.textContent===text,"Extrusion depth: "+values.lengthBefore+" "+symbol);
      expect(await apply.isEnabled()).toBe(true);
      expect(await page.locator("#ifc-depth-quantity-note").textContent()).toContain("GrossVolume");
      await assertQuantities(page,unit,false);
      await apply.click();
      await page.locator("#undo:enabled").waitFor();
      const native=await exactExport(page);
      expect(native.toString()).toBe(after);
      const capture=process.env.IFC_COLUMN_QTO_CAPTURE;
      if(capture&&unit==="inches"){
        expect(basename(capture)).toBe(capture);
        await Bun.write(resolve(import.meta.dirname,"🗑️generated",capture),native);
      }
      await assertQuantities(page,unit,true);
      await page.locator("#undo").click();
      await page.locator("#redo:enabled").waitFor();
      expect((await exactExport(page)).toString()).toBe(before);
      await page.locator("#redo").click();
      await page.locator("#redo:disabled").waitFor();
      expect((await exactExport(page)).toString()).toBe(after);
      await page.close();
    }
  }finally{await browser.close();await closeStaticSite(server);}
},90000);

test("authored depth remains readable when attached quantities make the edit ambiguous",async()=>{
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const source=original(),page=await browser.newPage({acceptDownloads:true});
    await open(page,origin,source);
    const input=page.locator("#ifc-column-depth"),apply=page.getByRole("button",{name:"Apply depth"});
    await input.fill("4.");
    expect(await apply.isDisabled()).toBe(true);
    await page.getByRole("button",{name:"Read depth"}).click();
    await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 3. m");
    expect(await apply.isDisabled()).toBe(true);
    expect(await page.locator("#ifc-column-unit-note").textContent()).toContain("prevent a safe edit");
    expect((await exactExport(page)).toString()).toBe(source);
  }finally{await browser.close();await closeStaticSite(server);}
},90000);
