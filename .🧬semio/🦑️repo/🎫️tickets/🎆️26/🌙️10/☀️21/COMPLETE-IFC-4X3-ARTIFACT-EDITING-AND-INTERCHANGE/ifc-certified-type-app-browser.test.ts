/** 🌐 Tests whole certified type geometry in the actual artifact editor. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const candidate=resolve(import.meta.dirname,"🗑️generated/type-solid-auth");
const pin="e6816c3311d1691c8de26e0175354ef572f3685212aab8b11ed762aa8ddac6c3";

async function ratio(page:Page){
 await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden);
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,right=0,top=height,bottom=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(pixels[(y*width+x)*4+3]!>=128){
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
  }
  return (right-left+1)/(bottom-top+1);
 });
}

test("the complete box in the actual type-map preview preserves native bytes and returns to the model",async()=>{
 await readPinnedStandaloneIfcSite(candidate,pin);
 const {server,origin}=await serveStaticSite(candidate);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   const bytes=Buffer.from(await makeMappedAuthoredBox());
   await page.locator("#file").setInputFiles({name:"box-type.ifc",buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("box-type.ifc"));
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   for(const [preset,expected] of [["top",1/3],["front",1/2],["side",3/2]] as const){
    await page.locator("#view-direction").selectOption(preset);
    await page.locator("#fit").click();
    expect(Math.abs(await ratio(page)-expected)).toBeLessThan(.045);
   }
   expect(await exactExport(page)).toEqual(bytes);
   await page.getByRole("button",{name:"Return to model",exact:true}).click();
   await page.getByRole("button",{name:"Preview type geometry",exact:true}).waitFor();
   await page.locator("#entity").selectOption("1001");
   await page.locator("#view-direction").selectOption("front");
   await page.locator("#fit").click();
   expect(Math.abs(await ratio(page)-.5)).toBeLessThan(.045);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(candidate,pin);
},100000);
