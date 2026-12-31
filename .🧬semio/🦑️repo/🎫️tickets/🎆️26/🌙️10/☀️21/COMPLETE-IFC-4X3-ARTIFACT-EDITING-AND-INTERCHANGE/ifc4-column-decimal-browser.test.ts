/** 🖊️ Reopens the actual native IFC export after a localized shorthand depth edit. */
import {expect, test} from "bun:test";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const web=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));
const record=(depth:string)=>"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,"+depth+");";
const waitDepth=(page:Page,value:string)=>page.waitForFunction(text=>
  document.querySelector("#ifc-column-depth-inspection")?.textContent===text,"Extrusionstiefe: "+value+" in");

test("shorthand depth exports valid IFC and history restores the authored source sign",async()=>{
  const manifest=process.env.IFC_POC_TEST_MANIFEST;
  if(manifest)expect((await inventory()).sha256).toBe(manifest);
  const base=inchColumnFixture().before;
  const before=base.replace(record("120."),record("+120."));
  const after=base.replace(record("120."),record("0.5"));
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"signed-column.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(before)});
    await selectProduct(page,512);
    await page.getByRole("button",{name:"Tiefe ablesen"}).click();
    await waitDepth(page,"+120.");
    const input=page.getByLabel("Extrusionstiefe (in)");
    await input.fill(",5");
    await input.press("Enter");
    await page.locator("#undo:enabled").waitFor();
    const exported=await exactExport(page);
    expect(exported.toString()).toBe(after);
    const api=new web.IfcAPI();await api.Init();
    const model=api.OpenModel(new Uint8Array(exported));
    try{expect(api.GetLine(model,509).Depth.value).toBe(0.5);}
    finally{api.CloseModel(model);api.Dispose();}
    await page.locator("#language").selectOption("en");
    await page.locator("#draft-save").click();
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.reload();
    await page.locator("#editor").waitFor();
    await restoreProbeDraft(page);
    expect((await exactExport(page)).toString()).toBe(after);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    await page.locator("#redo").click();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(after);
    const freshPage=await browser.newPage({acceptDownloads:true});
    freshPage.setDefaultTimeout(10000);
    await freshPage.goto(origin);
    await freshPage.locator("#language").selectOption("en");
    await freshPage.locator("#editor").waitFor();
    await freshPage.locator("#file").setInputFiles({name:"reopened-column.ifc",mimeType:"application/x-ifc",buffer:exported});
    await selectProduct(freshPage,512);
    await freshPage.getByRole("button",{name:"Read depth"}).click();
    await freshPage.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 0.5 in");
    expect((await exactExport(freshPage)).toString()).toBe(after);
  }finally{await browser.close();await closeStaticSite(server);}
},90000);
