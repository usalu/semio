/** 🖥️ Checks signed native texture samples after the requested viewport frame is published. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {makeSignedTextureFixture} from "./ifc-texture-signed-fixture.ts";
import vectors from "./ifc-texture-signed-cases.json";
import image from "./ifc-texture-preview.json";

const directory=resolve(import.meta.dirname,"🗑️generated/repeat-portable-auth"),pin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
const hosting=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(hosting).href);
const sampleAxis=[-.75,-.25,.25,.75];
const coordinates=[-.69,-.48,.23,.47].flatMap(y=>sampleAxis.map(x=>[x,y] as const));
const colors=image.expectedPixels.map(pixel=>pixel.rgba);

test("signed texture coordinates repeat on both sides of zero in type and placed IFC previews",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try {
  const browser=await chromium.launch({args:["--enable-unsafe-swiftshader"]});
  try{
   const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor();
   for(const [index,vector] of vectors.cases.slice(0,2).entries())for(const placed of [false,true]){
    const buffer=Buffer.from(await makeSignedTextureFixture(vector,placed));
    const name="signed-texture-"+index+"-"+(placed?"placed":"type")+".ifc";
    await page.locator("#file").setInputFiles({name,mimeType:"application/octet-stream",buffer});
    await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
    await page.locator("#entity").selectOption(placed?"1001":"43");
    if(!placed)await page.locator("#type-preview").click();
    await page.waitForFunction(expected=>document.querySelector("#status")?.textContent?.includes("Pixel texture")&&
     document.querySelector<HTMLElement>("#frame-controls")?.hidden&&document.querySelector<HTMLButtonElement>("#download-preview")?.disabled===false&&
     document.querySelector("#type-preview")?.textContent?.trim()===expected,placed?"Preview type geometry":"Return to model");
    const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement,{samples,fit})=>{
     const context=canvas.getContext("2d")!,base=Math.min(canvas.width,canvas.height)*.35;
     const c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5),fittedWidth=2*(c+s)*base,fittedHeight=fittedWidth*pitch;
     const scale=base*(fit?Math.min(canvas.width*.8/fittedWidth,canvas.height*.8/fittedHeight):1);
     return samples.map(([x,y])=>Array.from(context.getImageData(Math.round(canvas.width/2+(c*x-s*y)*scale),
      Math.round(canvas.height/2+pitch*(s*x+c*y)*scale),1,1).data));
    },{samples:coordinates,fit:!placed});
    const indexOf=(offset:number,extent:number,input:number)=>{
     const uv=(offset+(input+1)*extent/2)*(vector.scale??1);
     return Math.floor((uv-Math.floor(uv))*2);
    };
    const [lower,right,top]=vector.coordinates;
    const expected=coordinates.map(([x,y])=>colors[
     indexOf(lower![0]!,right![0]!-lower![0]!,x)+2*indexOf(lower![1]!,top![1]!-lower![1]!,y)
    ]);
    expect(pixels).toEqual(expected);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await download.path())).toEqual(buffer);
   }
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
