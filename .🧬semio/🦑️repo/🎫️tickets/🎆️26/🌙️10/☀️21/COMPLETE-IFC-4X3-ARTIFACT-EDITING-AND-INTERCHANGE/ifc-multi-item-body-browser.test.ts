/** 🖼️ Checks two direct IFC Body items under one isolated native product. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit,type Page} from "playwright";
import {makeMultiItemBodyFixture} from "./ifc-multi-item-body-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

async function open(page:Page,bytes:Buffer,name:string){
 await page.locator("#file:enabled").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
 await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
 await page.locator("#entity").selectOption("1001");
}

test("isolating one product keeps the two native Body pieces and exports unchanged STEP",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   const bytes=Buffer.from(await makeMultiItemBodyFixture());
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   await open(page,bytes,"multi-item-ifc-body.ifc");
   await page.locator("#isolate:enabled").click();
   await page.locator("#view-direction").selectOption("top");
   await page.locator("#fit").click();
   await page.locator("#download-preview:enabled").waitFor();
   const surface=page.locator("#view");
   await surface.screenshot();
   const pieces=await surface.evaluate((canvas:HTMLCanvasElement)=>{
    const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
    let spans=0,previous=false;
    for(let x=0;x<width;x++){
     let painted=false;
     for(let y=0;y<height;y++)if(data[(y*width+x)*4+3]!>=128){painted=true;break;}
     if(painted&&!previous)spans++;
     previous=painted;
    }
    return spans;
   });
   expect(pieces).toBe(2);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
