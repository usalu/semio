/** 🌐 Tests native edits and retained IFC surface appearance in Chromium. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makeStyledSolidFixture} from "./ifc-styled-solid-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

const directory=resolve(import.meta.dirname,"🗑️generated/edited-solid-auth");
const pin="146902e6788c57f7a381272fa421971d980f0fff475ef1a8515c2514c77dafc8";
async function authoredRaster(page:Page){
 await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden);
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,right=0,top=height,bottom=0,colored=0,transparent=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++){
   const i=(y*width+x)*4;
   if(pixels[i+3]!>=128){left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);}
   if(Math.abs(pixels[i]!-32)<=3&&Math.abs(pixels[i+1]!-128)<=3&&Math.abs(pixels[i+2]!-223)<=3){
    colored++;
    if(pixels[i+3]!>=190&&pixels[i+3]!<=246)transparent++;
   }
  }
  return {ratio:(right-left+1)/(bottom-top+1),colored,transparent};
 });
}
async function inspect(page:Page,preset:string,expected:number){
 await page.locator("#view-direction").selectOption(preset);
 await page.locator("#fit").click();
 const frame=await authoredRaster(page);
 expect(frame.ratio).toBeCloseTo(expected,1);
 expect(frame.colored).toBeGreaterThan(100);
 expect(frame.transparent).toBeGreaterThan(100);
}

test("a styled native shell stays interactive through rename, export and Undo",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   const original=await makeStyledSolidFixture(),bytes=Buffer.from(original);
   expect(original.split("'Textured panel'")).toHaveLength(2);
   await page.locator("#file").setInputFiles({name:"oblique-styled.ifc",buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("oblique-styled.ifc"));
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   await inspect(page,"front",1/2);
   await page.getByRole("button",{name:"Return to model",exact:true}).click();
   await page.getByRole("button",{name:"Preview type geometry",exact:true}).waitFor();
   await page.locator("#entity").selectOption("1001");
   await inspect(page,"front",1/4);
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#name").fill("Inspected oblique panel");
   await page.locator("#apply").click();
   await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#undo")?.disabled===false);
   await inspect(page,"top",4/9);
   expect(await exactExport(page)).toEqual(Buffer.from(original.replace("'Textured panel'","'Inspected oblique panel'")));
   await page.locator("#undo").click();
   await page.waitForFunction(()=>document.querySelector<HTMLInputElement>("#name")?.value==="Textured panel");
   await inspect(page,"side",9/16);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
