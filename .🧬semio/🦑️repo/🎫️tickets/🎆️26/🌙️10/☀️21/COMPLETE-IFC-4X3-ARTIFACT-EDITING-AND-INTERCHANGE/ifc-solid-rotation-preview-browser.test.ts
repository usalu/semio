/** 🌐 Checks that native rotation of a private IFC placement retains the certified tunnel. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {writeFile} from "node:fs/promises";
import {chromium,webkit,type Page} from "playwright";
import {makePrivateSolidPlacementFixture} from "./ifc-private-solid-placement-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

async function quadrants(page:Page){
 await page.locator("#view-direction").selectOption("top");
 await page.locator("#fit").click();
 await page.locator("#download-preview:enabled").waitFor();
 const surface=page.locator("#view");
 await surface.screenshot();
 return surface.evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  const painted=(x:number,y:number)=>data[(y*width+x)*4+3]!>=128;
  let left=width,right=0,top=height,bottom=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(painted(x,y)){
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
  }
  if(right-left<32||bottom-top<32)return [];
  const outer=[.25,.75].flatMap(y=>[.25,.75].map(x=>painted(Math.round(left+x*(right-left)),Math.round(top+y*(bottom-top)))));
  return [...outer,painted(Math.round((left+right)/2),Math.round((top+bottom)/2))];
 });
}

test("rotation of a private native placement retains the certified tunnel and exact history",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   const bytes=Buffer.from(await makePrivateSolidPlacementFixture()),name="implicit-planar-bounds.ifc";
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   await page.locator("#file:enabled").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption("1001");
   const model=await quadrants(page);
   expect(model).toEqual([true,true,true,true,false]);
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#inspect-geometry").click();
   await page.locator("#rotation-degrees").fill("45");
   await page.locator("#rotation-apply").click();
   const rotated=await exactExport(page);
   expect(rotated.toString()).toContain("#8000=IFCAXIS2PLACEMENT3D(#8001,#8002,#8003);");
   expect(rotated.toString()).toContain("#8002=IFCDIRECTION((0.,0.,1.));");
   expect(rotated.toString()).toContain("#8003=IFCDIRECTION(");
   await page.locator("#view-direction").selectOption("top");
   await page.locator("#fit").click();
   await page.locator("#download-preview:enabled").waitFor();
   const surface=page.locator("#view");
   await surface.screenshot();
   expect(await surface.evaluate((canvas:HTMLCanvasElement)=>{
    const {width,height}=canvas,ctx=canvas.getContext("2d")!,x=width>>1,y=height>>1;
    const column=ctx.getImageData(x,0,1,height).data;
    let edge=height-1;
    while(edge>y&&column[edge*4+3]!<128)edge--;
    return [column[y*4+3]!>=128,edge-y>12&&column[Math.round(y+0.75*(edge-y))*4+3]!>=128];
   })).toEqual([false,true]);
   const capture=process.env.IFC_ROTATION_SOLID_CAPTURE;
   if(capture)await writeFile(capture,rotated);
   await page.locator("#undo").click();
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#redo").click();
   expect(await exactExport(page)).toEqual(rotated);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
