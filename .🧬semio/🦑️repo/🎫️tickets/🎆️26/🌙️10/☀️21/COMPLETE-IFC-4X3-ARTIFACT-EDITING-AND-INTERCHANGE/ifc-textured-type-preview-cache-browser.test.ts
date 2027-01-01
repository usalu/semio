/** 🌐 Verifies immediate reuse of a small authored Type texture within one IFC revision. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit} from "playwright";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

test("small restored Type textures reopen immediately and are regenerated after a native edit",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   const fixture=await makeIfcTexturePreviewFixture({preserveTransform:true,placed:true});
   const text=fixture.toString("utf8").replace(/^#58\s*=.*;$/mu,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,2.);");
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   await page.locator("#file:enabled").setInputFiles({name:"small-type-texture.ifc",buffer:Buffer.from(text),mimeType:"application/x-ifc"});
   await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("small-type-texture.ifc"));
   const entity=page.locator("#entity"),toggle=page.locator("#type-preview"),modelButton=page.getByRole("button",{name:"Return to model",exact:true});
   await entity.selectOption("43");
   await toggle.click();
   await modelButton.waitFor();
   expect(await page.locator("#status").textContent()).toContain("Pixel texture");
   const canvas=page.locator("#view"),painted=await canvas.screenshot();
   await modelButton.click();
   const immediate=()=>toggle.evaluate((button:HTMLButtonElement)=>{button.click();return button.textContent;});
   expect(await immediate()).toBe("Return to model");
   expect(await canvas.screenshot()).toEqual(painted);
   await modelButton.click();
   await entity.selectOption("1001");
   await page.locator("#name").fill("Revised texture owner");
   await page.locator("#apply").click();
   await page.locator("#undo:enabled").waitFor();
   await entity.selectOption("43");
   expect(await immediate()).not.toBe("Return to model");
   await modelButton.waitFor();
   expect(await canvas.screenshot()).toEqual(painted);
   expect((await exactExport(page)).toString()).toBe(text.replace("'Textured panel'","'Revised texture owner'"));
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
