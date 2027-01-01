/** 🖼️ Checks native cavity boundaries through wireframe and verifies exact IFC downloads. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit,type Page} from "playwright";
import {makeVoidedPlanarBrepFixture} from "./ifc-voided-planar-brep-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

async function cavityEdges(page:Page){
 await page.locator("#view-direction").selectOption("top");
 await page.locator("#fit").click();
 const toggle=page.locator("#wireframe");
 if(await toggle.getAttribute("aria-pressed")!=="true")await toggle.click();
 const testPixels=()=>page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  const painted=(x:number,y:number)=>data[(y*width+x)*4+3]!>=96;
  let left=width,right=0,top=height,bottom=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(painted(x,y)){
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
  }
  if(right-left<45||bottom-top<45)return [];
  const y=Math.round(top+.53*(bottom-top));
  return [.22,1/3,2/3,.78].map(value=>{
   const x=Math.round(left+value*(right-left));
   return [-3,-2,-1,0,1,2,3].some(offset=>painted(x+offset,y));
  });
 });
 for(let attempt=0;attempt<24;attempt++){
  const result=await testPixels();
  if(result.length===4&&!result[0]&&result[1]&&result[2]&&!result[3])break;
  await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
 }
 expect(await testPixels()).toEqual([false,true,true,false]);
}

test("native model and type wireframes reveal both enclosed cavity walls and preserve exact IFC",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   const bytes=Buffer.from(await makeVoidedPlanarBrepFixture()),name="voided-planar-brep.ifc";
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   await page.locator("#file:enabled").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption("1001");
   await cavityEdges(page);
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   await cavityEdges(page);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
