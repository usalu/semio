/** 🌐 A nearby material commit must preserve a German native IFC quantity draft. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

test("the native quantity draft survives another IFC edit, language change, recheck and Undo",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),original=await Bun.file(fixture).text();
 const materialOnly=original.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Edited concrete');");
 const edited=materialOnly.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,$,2755.E-1);");
 expect(materialOnly).not.toBe(original);
 expect(edited).not.toBe(materialOnly);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({acceptDownloads:true});
   page.setDefaultTimeout(10000);
   await page.goto(origin);
   await page.locator("#language").selectOption("de");
   await page.locator("#editor").waitFor();
   await page.locator("#file:enabled").setInputFiles(fixture);
   await page.locator("#entity-search:enabled").fill("44");
   await page.locator('#entity option[value="44"]').waitFor({state:"attached"});
   await page.locator("#entity").selectOption("44");
   await page.locator("#inspect-properties").click();
   await page.locator('#property-selector option[value="o:57:56:54"]').waitFor({state:"attached"});
   await page.locator("#property-selector").selectOption("o:57:56:54");
   await page.getByRole("button",{name:"Bearbeitung prüfen",exact:true}).click();
   await page.locator("#property-apply:enabled").waitFor();
   const field=page.locator("#property-number");
   await field.fill("275,5");
   await page.locator("#inspect-materials").click();
   await page.locator('#material-rows button[data-material-id="52"]').waitFor();
   await page.locator("#material-create-title").click();
   await page.locator("#material-create-name").fill("Edited concrete");
   await page.locator("#material-create-apply").click();
   await page.getByRole("button",{name:"Entwurf erneut prüfen",exact:true}).waitFor();
   expect(await page.locator("#property-apply").isDisabled()).toBe(true);
   expect(await field.inputValue()).toBe("275,5");
   expect((await exactExport(page)).toString()).toBe(materialOnly);
   await page.locator("#language").selectOption("en");
   const recheck=page.getByRole("button",{name:"Recheck retained draft",exact:true});
   await recheck.focus();
   await recheck.press("Enter");
   await page.locator("#property-apply:enabled").waitFor();
   expect(await field.evaluate(node=>node===document.activeElement)).toBe(true);
   expect(await field.inputValue()).toBe("275,5");
   expect(await page.locator("#property-type").textContent()).toContain("Project unit: mm");
   await page.locator("#property-apply").click();
   await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("Property updated"));
   expect((await exactExport(page)).toString()).toBe(edited);
   await page.locator("#undo").click();
   await page.locator("#redo:enabled").waitFor();
   expect((await exactExport(page)).toString()).toBe(materialOnly);
   await page.locator("#undo").click();
   await page.locator("#undo:disabled").waitFor();
   expect((await exactExport(page)).toString()).toBe(original);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
