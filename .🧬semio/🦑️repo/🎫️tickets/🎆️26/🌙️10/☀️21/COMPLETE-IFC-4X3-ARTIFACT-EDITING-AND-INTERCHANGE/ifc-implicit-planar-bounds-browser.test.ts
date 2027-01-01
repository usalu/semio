/** 🌐 Checks the connected IFC tunnel silhouette and exact exports in both preview routes. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit,type Page} from "playwright";
import {makeImplicitPlanarBoundsFixture} from "./ifc-implicit-planar-bounds-fixture.ts";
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

test("unmarked native face bounds preserve the IFC through-hole and its exact bytes",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   const bytes=Buffer.from(await makeImplicitPlanarBoundsFixture()),name="implicit-planar-bounds.ifc";
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   await page.locator("#file:enabled").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption("1001");
   const model=await quadrants(page);
   expect(model).toEqual([true,true,true,true,false]);
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   const type=await quadrants(page);
   expect(type).toEqual([true,true,true,true,false]);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
