/** 📏 Verifies that scale equality cannot confer authority to edit an IFC4 depth. */
import assert from "node:assert/strict";
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Ajv from "ajv";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";
import cases from "./IFC4-PREVIEW-LENGTH-CASES.json";
import schema from "./IFC4-PREVIEW-LENGTH-CASES.schema.json";

const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const {before}=inchColumnFixture();

function declaredLength(row: typeof cases[number]): string {
  if(row.kind==="si"){
    assert.equal(before.split("#1302,#9").length,2);
    const si=before.replace("#1302,#9","#8,#9");
    return row.scale===1?si:si.replace("#8=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)","#8=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)");
  }
  if(row.scale===0.0254)return before;
  return before.replace("IFCLENGTHMEASURE(0.0254)","IFCLENGTHMEASURE("+row.scale.toFixed(3)+")").replace("'INCH'","'CUSTOM_LENGTH'");
}

test("IFC4 assigned unit kind is verified separately from its numeric scale",async()=>{
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  const manifest=process.env.IFC_POC_TEST_MANIFEST;
  if(manifest)expect((await inventory()).sha256).toBe(manifest);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  const api=new web.IfcAPI();await api.Init();
  try{
    for(const row of cases){
      const page=await browser.newPage({acceptDownloads:true});
      page.setDefaultTimeout(7500);
      await page.goto(origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor();
      const source=declaredLength(row);
      const model=api.OpenModel(new TextEncoder().encode(source));
      try{
        const assignment=api.GetLine(model,12),id=assignment.Units[0].value,unit=api.GetLine(model,id);
        expect(unit.constructor.name).toBe(row.kind==="si"?"IfcSIUnit":"IfcConversionBasedUnit");
        if(row.kind==="conversion")expect(api.GetLine(model,unit.ConversionFactor.value).ValueComponent.value).toBe(row.scale);
      }finally{api.CloseModel(model);}
      await page.locator("#file").setInputFiles({name:row.label+".ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
      await selectProduct(page,512);
      const input=page.locator("#ifc-column-depth"),apply=page.locator("#ifc-column-depth-apply");
      await input.fill("140");
      expect(await apply.isEnabled()).toBe(row.kind==="si");
      await page.getByRole("button",{name:"Read depth"}).click();
      if(row.depth){
        await page.waitForFunction(text=>document.querySelector("#ifc-column-depth-inspection")?.textContent===text,"Extrusion depth: "+row.depth);
        expect(await apply.isEnabled()).toBe(true);
      }else{
        await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent?.includes("unavailable"));
        expect(await apply.isDisabled()).toBe(true);
      }
      expect((await exactExport(page)).toString()).toBe(source);
      await page.close();
    }
  }finally{api.Dispose();await browser.close();await closeStaticSite(server);}
},90000);
