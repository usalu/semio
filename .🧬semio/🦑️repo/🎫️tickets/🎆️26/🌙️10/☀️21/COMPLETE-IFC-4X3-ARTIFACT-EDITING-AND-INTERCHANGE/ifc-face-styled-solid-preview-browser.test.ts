/** 🌈 Checks the rendered IFC face colors and native export from both preview routes. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makeFaceStyledFixture} from "./ifc-face-styled-solid-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
import vector from "./ifc-face-styled-solid-cases.json";

const directory=resolve(import.meta.dirname,"🗑️generated/face-solid-auth");
const pin="8442bc0350044034376d64d9b3bd8e56a134845915f4e10302e7162225a57da6";
const expected=vector.colors.map(row=>row.slice(0,3).map(channel=>channel*255));
async function inspect(page:Page){
 const maximum=expected.map(()=>0);
 for(const direction of ["top","bottom","front","back","side","left"]){
  await page.locator("#view-direction").selectOption(direction);
  await page.locator("#fit").click();
  await page.waitForFunction(()=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
   document.querySelector<HTMLElement>("#frame-controls")?.hidden);
  const surface=page.locator("#view");
  await surface.screenshot();
  const counts=await surface.evaluate((canvas:HTMLCanvasElement,palette)=>{
   const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
   const colors=palette.map(()=>0);
   for(let i=0;i<data.length;i+=4){
    if(data[i+3]!==255)continue;
    for(const [color,[r,g,b]] of palette.entries())if(data[i]===r&&data[i+1]===g&&data[i+2]===b)colors[color]!++;
   }
   return colors;
  },expected);
  for(const [index,count] of counts.entries())maximum[index]=Math.max(maximum[index]!,count);
 }
 expect(maximum.every(count=>count>100)).toBe(true);
}

test("all four native face shades remain visible through the type and reflected occurrence views",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {server,origin}=await serveStaticSite(directory);
 try{
  const browser=await chromium.launch();
  try{
   const page=await browser.newPage({viewport:{width:1200,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor({state:"visible"});
   const bytes=Buffer.from(await makeFaceStyledFixture("all",true)),name="colored-shell.ifc";
   await page.locator("#file").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
   try{
    await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   }catch(error){throw new Error("Opening "+name+": "+await page.locator("#status").textContent(),{cause:error});}
   await page.locator("#entity").selectOption("43");
   await page.locator("#type-preview").click();
   await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
   await inspect(page);
   expect(await exactExport(page)).toEqual(bytes);
   await page.getByRole("button",{name:"Return to model",exact:true}).click();
   await page.locator("#entity").selectOption("1001");
   await inspect(page);
   expect(await exactExport(page)).toEqual(bytes);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
