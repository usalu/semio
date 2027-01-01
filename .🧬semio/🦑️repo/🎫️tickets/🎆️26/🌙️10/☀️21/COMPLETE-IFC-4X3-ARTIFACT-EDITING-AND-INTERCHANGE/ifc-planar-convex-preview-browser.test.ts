/** 🌐 Verifies the oblique IFC shell in the real mounted preview routes and native export. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makePlanarConvexFixture} from "./ifc-planar-convex-solid-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

const directory=resolve(import.meta.dirname,"🗑️generated/convex-auth");
const pin="18c1de5171d9ef0b846eac154f79088b2a4c1b30aee2fa62774298bf379aeef6";

async function rasterRatio(page:Page){
 await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden);
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,right=0,top=height,bottom=0,population=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(pixels[(y*width+x)*4+3]!>=128){
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);population++;
  }
  if(population===0||right<=left||bottom<=top)throw Error("missing canvas geometry");
  return (right-left+1)/(bottom-top+1);
 });
}

test("an oblique authored IFC body renders as a type and placed model and exports byte-for-byte",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   const bytes=Buffer.from(await makePlanarConvexFixture());
   await page.locator("#file").setInputFiles({name:"oblique.ifc",buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("oblique.ifc"));
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   for(const [preset,expected] of [["top",2/3],["front",1/2],["side",3/4]] as const){
    await page.locator("#view-direction").selectOption(preset);
    await page.locator("#fit").click();
    expect(await rasterRatio(page)).toBeCloseTo(expected,1);
   }
   expect(await exactExport(page)).toEqual(bytes);
   await page.getByRole("button",{name:"Return to model",exact:true}).click();
   await page.getByRole("button",{name:"Preview type geometry",exact:true}).waitFor();
   await page.locator("#entity").selectOption("1001");
   await page.locator("#view-direction").selectOption("front");
   await page.locator("#fit").click();
   expect(await rasterRatio(page)).toBeCloseTo(0.5,1);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
},60000);
