/** 🖥️ Samples remapped IFC texture corners in both preview entry points. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {makePnTextureFixture,pnRows,pnPixelSamples as samples} from "./ifc-texture-pn-fixture.ts";
import vector from "./ifc-texture-pn.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const hosting=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(hosting).href);
test("PnIndex texture survives both preview routes and exact native export",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
  page.setDefaultTimeout(25000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  const download=async()=>{
   const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
   return readFile(await file.path());
  };
  const open=async(buffer:Buffer,name:string,placed:boolean)=>{
   await page.locator("#file").setInputFiles({name,mimeType:"application/octet-stream",buffer});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption(placed?"1001":"43");
   if(!placed)await page.locator("#type-preview").click();
  };
  for(const placed of [false,true]){
   const buffer=Buffer.from(await makePnTextureFixture(placed));
   await open(buffer,placed?"pn-placed.ifc":"pn-type.ifc",placed);
   await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
   await page.locator("#view").screenshot();
   const actual=await page.locator("#view").evaluate((canvas:HTMLCanvasElement,{points,fit})=>{
    const context=canvas.getContext("2d")!,base=Math.min(canvas.width,canvas.height)*.35;
    const c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5);
    const fittedWidth=2*(c+.75*s)*base,fittedHeight=2*pitch*(s+.75*c)*base;
    const scale=base*(fit?Math.min(canvas.width*.8/fittedWidth,canvas.height*.8/fittedHeight):1);
    return points.map(([worldX,worldY])=>{
     const x=(worldX-2)/2,y=(worldY-1.5)/2;
     return Array.from(context.getImageData(Math.round(canvas.width/2+(c*x-s*y)*scale),
      Math.round(canvas.height/2+pitch*(s*x+c*y)*scale),1,1).data);
    });
   },{points:samples.map(row=>row[0]),fit:!placed});
   expect(actual).toEqual(samples.map(row=>row[1]));
   expect(await download()).toEqual(buffer);
  }
  const original=Buffer.from(await makePnTextureFixture(false));
  const unsupported=Buffer.from(original.toString("utf8").replace(pnRows(vector.uvTriangles),"((3,1,9),(2,4,1))"));
  expect(unsupported.equals(original)).toBe(false);
  await open(unsupported,"pn-invalid-uv.ifc",false);
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Type geometry"));
  expect(await page.locator("#status").textContent()).not.toContain("Pixel texture");
  expect(await download()).toEqual(unsupported);
  await open(original,"pn-restored.ifc",false);
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
  expect(await download()).toEqual(original);
 }finally{await browser.close();await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
