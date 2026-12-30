import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("reference axes keep keyboard focus and reuse the verified document revision",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const source=(await readFile(fixture)).toString("utf8"),tail=/ENDSEC;\s*END-ISO-10303-21;/u;
 const additional=Array.from({length:5800},(_,i)=>"#"+(900000+i)+"=IFCCARTESIANPOINT((0.,0.));\r\n").join("");
 const bytes=Buffer.from(source.replace(tail,match=>additional+match));
 expect(bytes.length).toBeGreaterThan(source.length);
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:390,height:900},acceptDownloads:true});
  page.setDefaultTimeout(15000);
  await page.goto(origin);
  await page.locator("#language").selectOption("de");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"grid-repeat.ifc",mimeType:"application/octet-stream",buffer:bytes});
  const axes=page.locator("#reference-axes");
  await page.waitForFunction(()=>document.querySelector("#reference-axes:not(:disabled)")).catch(async error=>{console.log(await page.locator("#status").textContent());throw error;});
  await axes.focus();await page.keyboard.press("Space");
  await page.waitForFunction(()=>document.querySelector("#reference-axes:not(:disabled)")?.getAttribute("aria-pressed")==="true");
  const focus=await page.evaluate(()=>document.activeElement?.id);
  await axes.click();
  const immediate=()=>axes.evaluate((button:HTMLButtonElement)=>{
   button.click();
   return {pressed:button.getAttribute("aria-pressed"),busy:!document.querySelector("#cancel")?.matches(":disabled")};
  });
  expect({focus,...await immediate()}).toEqual({focus:"reference-axes",pressed:"true",busy:false});
  const download=page.waitForEvent("download");
  await page.locator("#export").click();
  expect((await readFile(await (await download).path())).equals(bytes)).toBe(true);
  await page.locator("#entity").selectOption("293");
  await page.locator("#name").fill("Bauwerk");
  await page.locator("#apply").click();
  await page.waitForFunction(()=>document.querySelector("#reference-axes:not(:disabled)")?.getAttribute("aria-pressed")==="false");
  expect(await immediate()).toEqual({pressed:"false",busy:true});
  await page.waitForFunction(()=>document.querySelector("#reference-axes:not(:disabled)")?.getAttribute("aria-pressed")==="true");
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
