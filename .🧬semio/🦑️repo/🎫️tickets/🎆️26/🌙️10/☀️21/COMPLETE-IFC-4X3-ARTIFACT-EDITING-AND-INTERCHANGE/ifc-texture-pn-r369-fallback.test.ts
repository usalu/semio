/** 🛡️ Checks the installed prior release refuses PnIndex and preserves source bytes. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {makePnTextureFixture} from "./ifc-texture-pn-fixture.ts";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const hosting=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(hosting).href);
test("prior release refuses PnIndex texture and exports exact native input",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
  page.setDefaultTimeout(25000);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  for(const [name,buffer,expected] of [
   ["plain.ifc",await makeIfcTexturePreviewFixture(),"Pixel texture"],
   ["pn.ifc",Buffer.from(await makePnTextureFixture(false)),"Some textures could not be displayed"],
  ] as const){
   await page.locator("#file").setInputFiles({name,mimeType:"application/octet-stream",buffer});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption("43");await page.locator("#type-preview").click();
   await page.waitForFunction(value=>document.querySelector("#status")?.textContent?.includes(value),expected);
   if(name==="pn.ifc")expect(await page.locator("#status").textContent()).not.toContain("Pixel texture");
   const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
   expect(await readFile(await file.path())).toEqual(buffer);
  }
 }finally{await browser.close();await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
