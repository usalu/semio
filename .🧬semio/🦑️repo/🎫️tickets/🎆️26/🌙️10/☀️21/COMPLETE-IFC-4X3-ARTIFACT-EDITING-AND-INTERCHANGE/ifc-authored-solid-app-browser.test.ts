/** 🌐 Tests whole-body interaction and native export for the authenticated AdvancedBrep candidate. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

const directory=resolve(import.meta.dirname,"🗑️generated/closed-solid-auth");
const pin="eff324b479be0fb453932b96e09b3373acff727f50626062550e7f4cbf8ad41b";
async function open(page:Page,name:string,buffer:Buffer){
 await page.locator("#file").setInputFiles({name,buffer,mimeType:"application/x-ifc"});
 await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
}
async function viewportSize(page:Page){
 await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden);
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,right=0,top=height,bottom=0;
  for(let y=0;y<height;y++)for(let x=0;x<width;x++){
   if(pixels[4*(y*width+x)+3]!<128)continue;
   left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
  }
  return [right-left+1,bottom-top+1];
 });
}
test("a complete AdvancedBrep supports orthographic inspection, native rename and exact Undo",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   const original=await makeMappedAuthoredBox(),bytes=Buffer.from(original);
   expect(new Bun.CryptoHasher("sha256").update(bytes).digest("hex")).toBe("ccc5b7ecb8c8a5327604b3ccb2bbd93afb3a5c6e91fb0baf6bfa075ef4bde9c1");
   await open(page,"closed-box.ifc",bytes);
   await page.locator("#entity").selectOption("1001");
   for(const [preset,ratio] of [["top",1/3],["front",1/2],["side",3/2]] as const){
    await page.locator("#view-direction").selectOption(preset);
    await page.locator("#fit").click();
    const [width,height]=await viewportSize(page);
    expect(width!).toBeGreaterThan(30);expect(height!).toBeGreaterThan(30);
    expect(Math.abs(width!/height!-ratio)).toBeLessThan(.045);
   }
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#name").fill("Inspected closed box");
   await page.locator("#apply").click();
   await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#undo")?.disabled===false);
   expect(await exactExport(page)).toEqual(Buffer.from(original.replace("'Textured panel'","'Inspected closed box'")));
   await page.locator("#undo").click();
   await page.waitForFunction(()=>document.querySelector<HTMLInputElement>("#name")?.value==="Textured panel");
   expect(await exactExport(page)).toEqual(bytes);
   const cube=Buffer.from(await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc")).arrayBuffer());
   await open(page,"authored-curved-cube.ifc",cube);
   expect(await page.locator("#download-preview").isDisabled()).toBe(true);
   expect(await exactExport(page)).toEqual(cube);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
