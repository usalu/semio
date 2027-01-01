/** 🔄 Exact quarter-turn pixels inside texel boundaries after a published viewport frame. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site";
import {makeSignedTextureFixture} from "./ifc-texture-signed-fixture";
import vectors from "./ifc-texture-signed-cases.json";
import image from "./ifc-texture-preview.json";
const directory=resolve(import.meta.dirname,"🗑️generated/repeat-portable-auth"),pin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const sampleAxis=[-.75,-.25,.25,.75],coordinates=[-.69,-.48,.23,.47].flatMap(y=>sampleAxis.map(x=>[x,y] as const)),colors=image.expectedPixels.map(pixel=>pixel.rgba);
const turns=[{axis1:"0.,1.",axis2:"-1.,0."},{axis1:"-1.,0.",axis2:"0.,-1."},{axis1:"0.,-1.",axis2:"1.,0."}];
const once=(text:string,before:string,after:string)=>{expect(text.split(before).length).toBe(2);return text.replace(before,()=>after)};
test("explicit authored quarter turns map pixels and preserve native IFC in both preview paths",async()=>{
 expect((await readPinnedStandaloneIfcSite(directory,pin)).size).toBe(10);const {origin,server}=await serveStaticSite(directory);let browser;
 try{
  browser=await chromium.launch({args:["--enable-unsafe-swiftshader"]});const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});page.setDefaultTimeout(15000);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();
  const vector=vectors.cases[0]!;
  for(const [index,turn] of turns.entries())for(const placed of [false,true]){
   let source=await makeSignedTextureFixture(vector,placed);
   source=once(source,"#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,2.);","#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,#900001,#60,2.);");
   source=once(source,"#59=IFCDIRECTION((1.,0.));",`#59=IFCDIRECTION((${turn.axis1}));\n#900001=IFCDIRECTION((${turn.axis2}));`);
   const bytes=Buffer.from(source),name="quarter-"+index+"-"+(placed?"placed":"type")+".ifc";
   await page.locator("#file").setInputFiles({name,mimeType:"application/octet-stream",buffer:bytes});await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   await page.locator("#entity").selectOption(placed?"1001":"43");if(!placed)await page.locator("#type-preview").click();await page.waitForFunction(expected=>document.querySelector("#status")?.textContent?.includes("Pixel texture")&&
    document.querySelector<HTMLElement>("#frame-controls")?.hidden&&document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
    document.querySelector("#type-preview")?.textContent?.trim()===expected,placed?"Preview type geometry":"Return to model");
   const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement,{samples,fit})=>{
    const context=canvas.getContext("2d")!,base=Math.min(canvas.width,canvas.height)*.35,c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5),fittedWidth=2*(c+s)*base,fittedHeight=fittedWidth*pitch,scale=base*(fit?Math.min(canvas.width*.8/fittedWidth,canvas.height*.8/fittedHeight):1);
    return samples.map(([x,y])=>Array.from(context.getImageData(Math.round(canvas.width/2+(c*x-s*y)*scale),Math.round(canvas.height/2+pitch*(s*x+c*y)*scale),1,1).data));
   },{samples:coordinates,fit:!placed});
   const [lower,right,top]=vector.coordinates,frac=(value:number)=>Math.floor((value-Math.floor(value))*2);
   const expected=coordinates.map(([x,y])=>{
    const u=(lower![0]!+(x+1)*(right![0]!-lower![0]!)/2)*2,v=(lower![1]!+(y+1)*(top![1]!-lower![1]!)/2)*2;
    const [a,b]=index===0?[-v,u]:index===1?[-u,-v]:[v,-u];return colors[frac(a!)+2*frac(b!)]!;
   });expect(pixels).toEqual(expected);
   const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);expect(await readFile((await download.path())!)).toEqual(bytes);
  }
 }finally{await browser?.close();await closeStaticSite(server)}
 expect((await readPinnedStandaloneIfcSite(directory,pin)).size).toBe(10);
},100000);
