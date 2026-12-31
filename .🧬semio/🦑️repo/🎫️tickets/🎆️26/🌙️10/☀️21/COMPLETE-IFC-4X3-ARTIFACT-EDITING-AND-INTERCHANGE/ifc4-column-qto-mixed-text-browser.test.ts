/** 🎚️ Verifies exact mixed column field and quantity history through native page controls. */
import {expect, test} from "bun:test";
import {chromium, type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const marker="'C1',$,$,#508";
const named=(source:string)=>source.replace(marker,"'Named',$,$,#508");
const described=(source:string)=>source.replace(marker,"'Named','Described',$,#508");
async function field(page:Page,key:string,value:string){
  await page.locator("#field").selectOption(key);
  await page.locator("#name").fill(value);
  await page.locator("#apply:enabled").click();
}
async function exact(page:Page,source:string){
  expect((await exactExport(page)).toString()).toBe(source);
}

test("column Name, depth quantities and Description share exact history and draft replay",async()=>{
  const manifest=process.env.IFC_POC_TEST_MANIFEST;
  if(manifest)expect((await inventory()).sha256).toBe(manifest);
  const {before,after}=columnQtoFixture("metres");
  expect(before.split(marker)).toHaveLength(2);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(15000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"mixed-column.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(before)});
    await selectProduct(page,512);
    await field(page,"name","Named");
    await exact(page,named(before));
    await page.getByRole("button",{name:"Read depth"}).click();
    await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 3. m");
    await page.getByLabel("Extrusion depth (m)").fill("4.");
    await page.getByRole("button",{name:"Apply depth"}).click();
    await exact(page,named(after));
    await field(page,"description","Described");
    await exact(page,described(after));
    for(const source of [named(after),named(before),before]){
      await page.locator("#undo:enabled").click();
      await exact(page,source);
    }
    for(const source of [named(before),named(after),described(after)]){
      await page.locator("#redo:enabled").click();
      await exact(page,source);
    }
    await page.locator("#draft-save").click();
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.reload();
    await page.locator("#editor").waitFor();
    await restoreProbeDraft(page);
    await exact(page,described(after));
  }finally{await browser.close();await closeStaticSite(server);}
},90000);
