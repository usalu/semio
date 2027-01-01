/** 📷 Confirms orthographic geometry and exact IFC download in the real editor. */
import {expect} from "bun:test";
import {chromium,type Page} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

async function measure(page:Page,preset:string){
 await page.locator("#view-direction").selectOption(preset);
 await page.locator("#fit").click();
 await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden);
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,right=0,top=height,bottom=0,population=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(pixels[(y*width+x)*4+3]!>=128){
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);population++;
  }
  return {ratio:(right-left+1)/(bottom-top+1),population};
 });
}

export async function checkPlanarBrowserPreview(directory:string,pin:string,name:string,bytes:Buffer<ArrayBuffer>){
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   const errors:string[]=[];
   page.on("pageerror",error=>errors.push(error.message));
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor({state:"visible"});
   await page.waitForFunction(()=>document.querySelector<HTMLInputElement>("#file")?.disabled===false);
   await page.locator("#file").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   try{
    await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   }catch(error){
    const status=await page.locator("#status").textContent();
    throw new Error("Opening "+name+": "+status+" "+errors.join("; "),{cause:error});
   }
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   for(const [preset,expected] of [["top",2/3],["front",1/2],["side",3/4]] as const){
    const raster=await measure(page,preset);
    expect(raster.population).toBeGreaterThan(100);
    expect(raster.ratio).toBeCloseTo(expected,1);
   }
   expect(await exactExport(page)).toEqual(bytes);
   await page.getByRole("button",{name:"Return to model",exact:true}).click();
   await page.locator("#entity").selectOption("1001");
   const placed=await measure(page,"front");
   expect(placed.population).toBeGreaterThan(100);
   expect(placed.ratio).toBeCloseTo(1/2,1);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
}
