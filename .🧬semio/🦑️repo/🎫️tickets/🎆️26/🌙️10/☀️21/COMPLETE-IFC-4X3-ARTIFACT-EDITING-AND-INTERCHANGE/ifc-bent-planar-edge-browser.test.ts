/** 🖼️ Samples the authored color boundary across a native bent IFC edge. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit,type Page} from "playwright";
import {makeBentPlanarEdgeFixture} from "./ifc-bent-planar-edge-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

async function twoPaintedRegions(page:Page){
 await page.locator("#view-direction").selectOption("bottom");
 await page.locator("#fit").click();
 await page.locator("#download-preview:enabled").waitFor();
 const canvas=page.locator("#view");
 await canvas.screenshot();
 const regions=await canvas.evaluate((surface:HTMLCanvasElement)=>{
  const {width,height}=surface,pixels=surface.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,right=0,top=height,bottom=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)if(pixels[(y*width+x)*4+3]!>=128){
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
  }
  if(right-left<60||bottom-top<60)return [];
  const y=Math.round(bottom-.5/6*(bottom-top));
  return [.12,.36,.66].map(x=>{
   const at=(y*width+Math.round(left+x/4*(right-left)))*4;
   return [...pixels.slice(at,at+4)];
  });
 });
 expect(regions).toEqual([[255,0,0,255],[0,0,255,255],[0,0,255,255]]);
}

async function coloredFixture(){
 const source=await makeBentPlanarEdgeFixture(),at=source.lastIndexOf("ENDSEC;");
 const styles=[3434,3439,3444,2878,2894,2910].flatMap((face,index)=>{
  const id=4200+index*4,color=index===0?"1.,0.,0.":index===2?"0.,0.,1.":"0.5,0.5,0.5";
  return [
   "#"+id+"=IFCCOLOURRGB($,"+color+");",
   "#"+(id+1)+"=IFCSURFACESTYLESHADING(#"+id+",0.);",
   "#"+(id+2)+"=IFCSURFACESTYLE($,.BOTH.,(#"+(id+1)+"));",
   "#"+(id+3)+"=IFCSTYLEDITEM(#"+face+",(#"+(id+2)+"),$);",
  ];
 });
 return Buffer.from(source.slice(0,at)+styles.join("\n")+"\n"+source.slice(at));
}

test("both previews retain the exact bent color border and export the original IFC",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   const bytes=await coloredFixture(),name="bent-planar-edge.ifc";
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   await page.locator("#file:enabled").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption("1001");
   await twoPaintedRegions(page);
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   await twoPaintedRegions(page);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
