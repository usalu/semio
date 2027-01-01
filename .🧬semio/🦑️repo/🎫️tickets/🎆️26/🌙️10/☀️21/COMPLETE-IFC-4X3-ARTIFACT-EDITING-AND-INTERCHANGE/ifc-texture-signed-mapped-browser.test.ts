/** 🖥️ Verifies signed textures on a placed mapped IFC occurrence and its type across engines. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,firefox,webkit,type Page} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {makeSignedMappedTextureFixture} from "./ifc-texture-signed-mapped-fixture.ts";
import cases from "./ifc-texture-signed-cases.json";
import image from "./ifc-texture-preview.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const hosting=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(hosting).href);
const sampleAxis=[-.75,-.25,.25,.75];
const coordinates=sampleAxis.flatMap(y=>sampleAxis.map(x=>[x,y+0.11] as const));

async function exported(page:Page):Promise<Buffer>{
 const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
 return readFile(await download.path());
}

async function pixels(page:Page,fit:boolean){
 await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
 await page.locator("#view").screenshot();
 return page.locator("#view").evaluate((canvas:HTMLCanvasElement,{samples,fit})=>{
  const context=canvas.getContext("2d")!,base=Math.min(canvas.width,canvas.height)*.35;
  const c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5),extent=2*(c+s)*base;
  const scale=base*(fit?Math.min(canvas.width*.8/extent,canvas.height*.8/(extent*pitch)):1);
  return samples.map(([x,y])=>Array.from(context.getImageData(Math.round(canvas.width/2+(c*x-s*y)*scale),
   Math.round(canvas.height/2+pitch*(s*x+c*y)*scale),1,1).data));
 },{samples:coordinates,fit});
}

const selectedEngine=process.env.IFC_SIGNED_ENGINE;
if(selectedEngine&&!["chromium","firefox","webkit"].includes(selectedEngine))throw new Error("Unknown signed texture engine");
for(const engine of [chromium,firefox,webkit].filter(engine=>!selectedEngine||engine.name()===selectedEngine)){
 test(engine.name()+" preserves a conformant signed mapped texture through preview, rename, export and Undo",async()=>{
  await readPinnedStandaloneIfcSite(directory,pin);
  const {origin,server}=await serveStaticSite(directory);
  try{
   const browser=await engine.launch();
   try{
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    page.setDefaultTimeout(15000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    for(const [index,vector] of cases.cases.slice(0,2).entries()){
     const source=await makeSignedMappedTextureFixture(vector),buffer=Buffer.from(source),name="signed-mapped-"+index+".ifc";
     await page.locator("#file").setInputFiles({name,buffer,mimeType:"application/x-ifc"});
     await page.waitForFunction(name=>document.querySelector("#document-filename")?.textContent?.includes(name),name);
     await page.locator("#entity").selectOption("1001");
     const [lower,right,top]=vector.coordinates;
     const tile=(a:number,b:number,p:number)=>{
      const uv=(a+(p+1)*(b-a)/2)*(vector.scale??1);
      return Math.floor((uv-Math.floor(uv))*2);
     };
     const expected=coordinates.map(([x,y])=>image.expectedPixels[tile(lower![0]!,right![0]!,x)+2*tile(lower![1]!,top![1]!,y)]?.rgba);
     expect(await pixels(page,false)).toEqual(expected);
     const field=page.locator("#name"),replacement="Mapped panel "+index;
     expect(await field.inputValue()).toBe("Textured panel");
     expect(await page.locator("#undo").isDisabled()).toBe(true);
     await field.fill(replacement);await page.locator("#apply").click();
     await page.locator("#undo:enabled").waitFor();await page.locator("#export:enabled").waitFor();
     expect(await exported(page)).toEqual(Buffer.from(source.replace("'Textured panel'","'"+replacement+"'")));
     await page.locator("#undo").click();await page.locator("#undo:disabled").waitFor();await page.locator("#redo:enabled").waitFor();
     expect(await exported(page)).toEqual(buffer);
     await page.locator("#entity").selectOption("43");
     await page.locator("#type-preview").click();
     expect(await pixels(page,true)).toEqual(expected);
     expect(await exported(page)).toEqual(buffer);
    }
   }finally{await browser.close();}
  }finally{await closeStaticSite(server);}
  await readPinnedStandaloneIfcSite(directory,pin);
 },120000);
}
