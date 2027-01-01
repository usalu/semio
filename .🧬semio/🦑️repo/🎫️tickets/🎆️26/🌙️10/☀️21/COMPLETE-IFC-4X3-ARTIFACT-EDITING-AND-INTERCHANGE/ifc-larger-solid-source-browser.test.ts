/** 🌐 Checks two distinct native IFC solids through native edit, export and Undo. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit,type Page} from "playwright";
import {makeLargerSolidSourceFixture} from "./ifc-larger-solid-source-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR??"");
const pin=process.env.IFC_POC_TEST_MANIFEST??"";
async function separatedOccurrences(page:Page){
 await page.locator("#view-direction").selectOption("front");
 await page.locator("#fit").click();
 await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden);
 const surface=page.locator("#view");
 await surface.screenshot();
 return surface.evaluate((canvas:HTMLCanvasElement)=>{
  const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  const cols=new Uint16Array(width);
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)
   if(data[(y*width+x)*4+3]!>=128)cols[x]!++;
  const groups:number[]=[];
  let run=0;
  for(const height of cols){
   if(height>=4){run++;continue;}
   if(run>=8)groups.push(run);
   run=0;
  }
  if(run>=8)groups.push(run);
  return groups;
 });
}

test("a larger native IFC keeps Model and Type paint through edit, exact export and Undo",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor({state:"visible"});
   await page.locator("#file:enabled").waitFor({state:"attached"});
   const original=await makeLargerSolidSourceFixture(),bytes=Buffer.from(original),name="larger-authored-shells.ifc";
   await page.locator("#file").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   try{
    await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   }catch(error){throw new Error("Opening "+name+": "+await page.locator("#status").textContent(),{cause:error});}
   await page.locator("#entity").selectOption("5001");
   expect(await page.locator("#name").inputValue()).toBe("Second textured panel");
   expect(await separatedOccurrences(page)).toHaveLength(2);
   await page.locator("#name").fill("Inspected second panel");
   await page.locator("#apply").click();
   await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#undo")?.disabled===false);
   expect(await separatedOccurrences(page)).toHaveLength(2);
   expect(await exactExport(page)).toEqual(Buffer.from(original.replace("'Second textured panel'","'Inspected second panel'")));
   await page.locator("#undo").click();
   await page.waitForFunction(()=>document.querySelector<HTMLInputElement>("#name")?.value==="Second textured panel");
   expect(await separatedOccurrences(page)).toHaveLength(2);
   expect(await exactExport(page)).toEqual(bytes);
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   expect((await separatedOccurrences(page)).length).toBeGreaterThan(0);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
