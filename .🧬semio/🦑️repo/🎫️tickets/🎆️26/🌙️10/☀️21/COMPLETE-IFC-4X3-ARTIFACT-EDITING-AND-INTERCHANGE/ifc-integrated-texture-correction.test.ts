/** 🖥️ Verifies authored texture orientation and the exact supported IFC transform boundary. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
import vector from "./ifc-texture-preview.json";

const directory=resolve(import.meta.dirname,"🗑️generated/integrated-auth");
const pin="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";

async function open(page:Page,name:string,buffer:Buffer,placed=false){
 await page.locator("#file").setInputFiles({name,buffer,mimeType:"application/x-ifc"});
 await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
 await page.locator("#entity").selectOption(placed?"1001":vector.typeId);
 if(!placed)await page.locator("#type-preview").click();
 await page.waitForFunction(label=>document.querySelector("#type-preview")?.textContent?.trim()===label&&
  document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden,placed?"Preview type geometry":"Return to model");
}

const status=(page:Page)=>page.locator("#status").textContent();

test("native texture corners, authored sidedness and unsupported transforms survive one open sequence",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage();
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   const simple=await makeIfcTexturePreviewFixture();
   await open(page,"texture-corners.ifc",simple);
   const readColours=()=>page.locator("#view").evaluate((canvas:HTMLCanvasElement,points)=>{
    const {width,height}=canvas,scale=Math.min(width,height)*.35;
    const cos=Math.cos(.7),sin=Math.sin(.7),pitch=Math.sin(.5),ctx=canvas.getContext("2d")!;
    return points.map(([x,y])=>[...ctx.getImageData(Math.round(width/2+(cos*x-sin*y)*scale),
     Math.round(height/2+pitch*(sin*x+cos*y)*scale),1,1).data]);
   },vector.expectedPixels.map(pixel=>pixel.xy));
   const colours=vector.expectedPixels.map(pixel=>pixel.rgba);
   expect(await readColours()).toEqual(colours);
   expect(await status(page)).toContain("Pixel texture");

   const official=await readFile(vector.fixture),raw=official.toString("utf8");
   expect(raw).toContain("#52= IFCSURFACESTYLE($,.POSITIVE.,(#54,#55));");
   await open(page,"official-positive-boiler.ifc",official);
   expect(await status(page)).toContain("Pixel texture");
   expect(await exactExport(page)).toEqual(official);

   const authored="#58= IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,48.);";
   expect(raw.split(authored)).toHaveLength(2);
   const unsupported=Buffer.from(raw.replace(authored,
    "#58= IFCCARTESIANTRANSFORMATIONOPERATOR2DNONUNIFORM(#59,$,#60,48.,96.);"));
   await open(page,"nonuniform-texture-operator.ifc",unsupported);
   expect(await status(page)).toContain("Texture transform unsupported");
   expect(await exactExport(page)).toEqual(unsupported);

   const placed=await makeIfcTexturePreviewFixture({placed:true});
   await open(page,"placed-texture-corners.ifc",placed,true);
   expect(await readColours()).toEqual(colours);
   expect(await status(page)).toContain("Pixel texture");
   expect<Buffer>(await exactExport(page)).toEqual(placed);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},120000);
