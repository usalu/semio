/** 🧱 Verifies exact material ownership through the sampled IFC2X3 preview open. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import fixtureCases from "./ifc-earlier-curved-ceiling-cases.json";

test("the composite preview retains native IFC2X3 material source authority",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const witness=fixtureCases.cases.find(row=>row.schema==="IFC2X3")!;
  const base=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
  const original=await Bun.file(resolve(base,witness.file)).text();
  expect(createHash("sha256").update(original).digest("hex")).toBe(witness.sha256);
  const bareSlot="(#104),#105);";
  expect(original.split(bareSlot)).toHaveLength(2);
  const input=original.replace(bareSlot,"(#104),#13);");
  const edited=input.replace("(#104),#13);","(#104),#25);");
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"ceiling-material-witness.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(input)});
    await page.waitForFunction(()=>!(document.querySelector("#entity-search") as HTMLInputElement).disabled);
    await selectProduct(page,witness.product);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    await page.locator("#diagnostics summary").click();
    const evidence=page.locator("#diagnostic-rows li").filter({hasText:"#"+witness.product}).filter({hasText:"sampled surface preview"});
    await evidence.waitFor({state:"visible",timeout:5000});
    expect(await evidence.count()).toBe(1);
    await page.locator("#inspect-materials").click();
    await page.locator('#material-rows button[data-material-id="13"]').waitFor({timeout:5000});
    const options=page.locator("#material-create-title");
    expect(await options.isVisible()).toBe(true);
    await options.click();
    const material=page.locator("#material-create-existing");
    if(!await material.isVisible())await page.locator("#material-edit-mode").click();
    await material.selectOption("25");
    await page.locator("#material-create-apply").click();
    await page.locator("#undo:enabled").waitFor();
    const exported=await exactExport(page);
    expect(exported).toEqual(Buffer.from(edited));
    const capture=process.env.IFC_CAPTURE_DIR;
    if(capture){
      await Bun.write(join(capture,"composite-input.ifc"),input);
      await Bun.write(join(capture,"composite-edited.ifc"),exported);
    }
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect(await exactExport(page)).toEqual(Buffer.from(input));
  }finally{await browser.close();await closeStaticSite(server)}
},30000);
