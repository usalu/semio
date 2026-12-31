/** 🧱 Verifies native authored IFC2X3 wall depth and neighboring viewport geometry. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import fixtureCase from "./ifc2x3-wall-depth-cases.json";

test("the authentic IFC2X3 wall edits in millimetres and exports the exact native revision",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const fixture=resolve(fixtureCase.fixture),original=await Bun.file(fixture).text();
  const existing="#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);";
  const updated=original.replace(existing,existing.replace("450.","600.5"));
  expect(updated).not.toBe(original);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(8000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").waitFor();
    await selectProduct(page,270549);
    const companion=page.locator("#selected-preview");
    if(await companion.isVisible()){
      await companion.click();
      await page.locator("#focus-selection:enabled").waitFor();
    }
    expect(await page.locator("#ifc-column-depth-apply").isDisabled()).toBe(true);
    await page.getByRole("button",{name:"Tiefe ablesen"}).click();
    await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusionstiefe: 450. mm");
    const before=await page.locator("#view").screenshot();
    await page.getByLabel("Extrusionstiefe (mm)").fill("600,5");
    await page.locator("#ifc-column-depth-apply").click();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(updated);
    expect(await page.locator("#view").screenshot()).not.toEqual(before);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(original);
    await page.locator("#redo").click();
    await page.locator("#redo:disabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(updated);
    await page.locator("#language").selectOption("en");
    await page.locator("#draft-save").click();
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.reload();
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await restoreProbeDraft(page);
    expect((await exactExport(page)).toString()).toBe(updated);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(original);
  }finally{await browser.close();await closeStaticSite(server);}
},45000);

test("wall depth and an independent IFC2X3 material replacement share exact export history",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const original=await Bun.file(resolve(fixtureCase.fixture)).text();
  const slot="(#663),#681);",bare="(#663),#667);",assigned="(#663),#294);";
  expect(original.split(slot)).toHaveLength(2);
  const source=original.replace(slot,bare);
  const depth=source.replace("#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);","#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,600.);");
  const mixed=depth.replace(bare,assigned);
  expect(depth).not.toBe(source);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"wellness-material-witness.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity-search:enabled").waitFor();
    await selectProduct(page,270549);
    await page.getByRole("button",{name:"Read depth"}).click();
    await page.getByLabel("Extrusion depth (mm)").fill("600.");
    await page.locator("#ifc-column-depth-apply").click();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(depth);
    await selectProduct(page,663);
    await page.locator("#inspect-materials").click();
    await page.locator('#material-rows button[data-material-id="667"]').waitFor();
    await page.locator("#material-create-title").click();
    const choice=page.locator("#material-create-existing");
    if(!await choice.isVisible())await page.locator("#material-edit-mode").click();
    await choice.selectOption("294");
    await page.locator("#material-create-apply").click();
    expect((await exactExport(page)).toString()).toBe(mixed);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(depth);
    await page.locator("#undo").click();
    await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#undo")?.disabled===true);
    expect((await exactExport(page)).toString()).toBe(source);
  }finally{await browser.close();await closeStaticSite(server);}
},45000);
