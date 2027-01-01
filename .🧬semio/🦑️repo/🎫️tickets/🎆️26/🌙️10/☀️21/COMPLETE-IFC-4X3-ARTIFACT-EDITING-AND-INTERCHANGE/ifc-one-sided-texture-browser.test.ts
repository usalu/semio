/** 🌐 Verifies real IFC previews switch authored texture sides without altering exports. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {makeSignedMappedTextureFixture} from "./ifc-texture-signed-mapped-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
import vectors from "./ifc-texture-signed-cases.json";

const dir=resolve(import.meta.dirname,"🗑️generated/one-side-auth");
const pin="d3b78bd83291562a6e03fcd50fa8800701330a008fbf0814b882a21ddc836154";
async function withEditor(run:(page:Page)=>Promise<void>){
 await readPinnedStandaloneIfcSite(dir,pin);
 const {server,origin}=await serveStaticSite(dir);
 try{
  const browser=await chromium.launch({args:["--enable-unsafe-swiftshader"]});
  try{
   const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
   page.setDefaultTimeout(20000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor();
   await run(page);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(dir,pin);
}
async function open(page:Page,bytes:Buffer,name:string,id:string){
 await page.locator("#file").setInputFiles({name,buffer:bytes,mimeType:"application/x-ifc"});
 await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
 await page.locator("#entity").selectOption(id);
}
async function ready(page:Page,fit:boolean){
 await page.waitForFunction(expected=>document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
  document.querySelector<HTMLElement>("#frame-controls")?.hidden&&document.querySelector("#type-preview")?.textContent?.trim()===expected,
 fit?"Return to model":"Preview type geometry");
}
async function countColours(page:Page){
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const area=canvas.width*canvas.height,rgba=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
  let saturated=0;
  for(let i=0;i<area;i++){
   const k=i*4,[r,g,b,a]=[rgba[k],rgba[k+1],rgba[k+2],rgba[k+3]];
   if(a===255&&((r===255&&g===0&&b===0)||(r===0&&g===255&&b===0)||(r===0&&g===0&&b===255)||(r===255&&g===255&&b===0)))saturated++;
  }
  return saturated;
 });
}
test("positive and negative IFC texture sides reverse between top and bottom in type and placed views",async()=>{
 await withEditor(async page=>{
  const original=await makeSignedMappedTextureFixture(vectors.cases[0]!);
  expect(original.split(".BOTH.")).toHaveLength(2);
  const direction=page.locator("#view-direction");
  for(const side of ["POSITIVE","NEGATIVE"]){
   const source=Buffer.from(original.replace(".BOTH.","."+side+"."));
   await open(page,source,side+".ifc","1001");
   for(const fit of [false,true]){
    if(fit){await page.locator("#entity").selectOption("43");await page.locator("#type-preview").click();}
    for(const preset of ["top","bottom"]){
     await direction.selectOption(preset);await ready(page,fit);
     const visible=(side==="POSITIVE")===(preset==="top"),samples=await countColours(page);
     if(visible)expect(samples).toBeGreaterThan(100);else expect(samples).toBe(0);
    }
    expect(await exactExport(page)).toEqual(source);
   }
  }
 });
},90000);

test("official positive-side boiler renders its authored texture and preserves exact IFC",async()=>{
 await withEditor(async page=>{
  const source=Buffer.from(await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/tessellation-with-pixel-texture.ifc")).arrayBuffer());
  await open(page,source,"official-boiler.ifc","43");
  await page.locator("#type-preview").click();
  await ready(page,true);
  expect(await page.locator("#status").textContent()).toContain("Pixel texture");
  expect(await countColours(page)).toBeGreaterThan(20);
  expect(await exactExport(page)).toEqual(source);
 });
},90000);
