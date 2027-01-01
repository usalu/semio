/** 🧪 Exercises the exact positive editor candidate through its ordinary type and native export UI. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {makeOpenTextureFixture} from "./ifc-open-texture-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const directory=resolve(import.meta.dirname,"🗑️generated/positive-editor-r370b"),pin="468c8222bd716d54607fb657b9686371e2bf86a1ab79622a3802912864f92a6f";
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
test("closed and open authored types render and preserve exact native exports",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href),{origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
 const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});page.setDefaultTimeout(25000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
 for(const [name,source] of [["closed.ifc",await makePositiveSolidFixture()],["open.ifc",await makeOpenTextureFixture()]] as const){
  const original=Buffer.from(source);await page.locator("#file").setInputFiles({name,mimeType:"application/octet-stream",buffer:original});if(await page.locator("#replace-model").isVisible())await page.locator("#replace-model-confirm").click();await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
  await page.locator("#entity").selectOption("43");await page.locator("#type-preview").click();await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
  const colorCount=()=>page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{const pixels=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;let count=0;for(let i=0;i<pixels.length;i+=4)if(pixels[i+3]===255&&((pixels[i]===255&&pixels[i+1]===0&&pixels[i+2]===0)||(pixels[i]===0&&pixels[i+1]===255&&pixels[i+2]===0)||(pixels[i]===0&&pixels[i+1]===0&&pixels[i+2]===255)||(pixels[i]===255&&pixels[i+1]===255&&pixels[i+2]===0)))count++;return count;});
  await page.locator("#view").screenshot();expect(await colorCount()).toBeGreaterThan(20);const before=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());await page.locator("#section-enabled").check();await page.locator("#section-axis").selectOption("x");await page.waitForFunction(prior=>(document.querySelector("#view") as HTMLCanvasElement).toDataURL()!==prior,before);expect(await colorCount()).toBeGreaterThan(0);
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);expect(await readFile((await download.path())!)).toEqual(original);
 }
 }finally{await browser.close();await closeStaticSite(server);}await readPinnedStandaloneIfcSite(directory,pin);
},100000);
