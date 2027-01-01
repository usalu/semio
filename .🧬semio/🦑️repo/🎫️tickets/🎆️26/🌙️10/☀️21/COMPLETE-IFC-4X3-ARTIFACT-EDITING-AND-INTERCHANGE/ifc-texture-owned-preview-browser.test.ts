/** 🧪 Verifies source-owned identity and repeating textures through normal IFC viewport entry points. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { makeIfcTexturePreviewFixture } from "./ifc-texture-preview-fixture.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import vector from "./ifc-texture-preview.json";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const hosting=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(hosting).href);
const sampleAxis=[-.75,-.25,.25,.75];
const coordinates=sampleAxis.flatMap(y=>sampleAxis.map(x=>[x,y+0.11]));
const colors=vector.expectedPixels.map(pixel=>pixel.rgba);
const expected=(scale:number)=>coordinates.map(([x,y])=>{
 const index=(n:number)=>Math.floor((n+1)*scale)%2;
 return colors[index(x!)+2*index(y!)]!;
});

test("both direct IFC preview entry points show authored identity and repeating UVs with exact export",async()=>{
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
  page.setDefaultTimeout(25000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  let lastOriginal=Buffer.alloc(0);
  for(const [placed,scale] of [[false,1],[false,2],[true,1],[true,2]] as const){
   let fixture=(await makeIfcTexturePreviewFixture({preserveTransform:true,placed})).toString("utf8").replace(
    /^#58\s*=.*;$/mu, "#58=IFCCARTESIANTRANSFORMATIONOPERATOR2D(#59,$,#60,"+scale+".);",
   );
   if(placed)fixture=fixture.replace(/^#1003\s*=.*;$/mu,
    "#1003=IFCLOCALPLACEMENT($,#1004);\n#1004=IFCAXIS2PLACEMENT3D(#1005,$,$);\n#1005=IFCCARTESIANPOINT((0.,0.,0.));");
   const buffer=Buffer.from(fixture);
   lastOriginal=buffer;
   const name=(placed?"placed":"type")+"-texture-x"+scale+".ifc";
   await page.locator("#file").setInputFiles({name,mimeType:"application/octet-stream",buffer});
   await page.waitForFunction(filename=>document.querySelector("#document-filename")?.textContent?.includes(filename),name);
   if(placed)await page.locator("#entity").selectOption("1001");
   else {
    await page.locator("#entity").selectOption("43");
    await page.locator("#type-preview").click();
   }
   await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
   await page.locator("#view").screenshot();
   const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement,{samples,fit})=>{
    const context=canvas.getContext("2d")!,base=Math.min(canvas.width,canvas.height)*.35;
    const c=Math.cos(.7),s=Math.sin(.7),pitch=Math.sin(.5);
    const fittedWidth=2*(c+s)*base,fittedHeight=fittedWidth*pitch;
    const scale=base*(fit?Math.min(canvas.width*.8/fittedWidth,canvas.height*.8/fittedHeight):1);
    return samples.map(([x,y])=>{
     const px=Math.round(canvas.width/2+(c*x!-s*y!)*scale);
     const py=Math.round(canvas.height/2+pitch*(s*x!+c*y!)*scale);
     return Array.from(context.getImageData(px,py,1,1).data);
    });
   },{samples:coordinates,fit:!placed});
   expect(pixels).toEqual(expected(scale));
   const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
   expect(await readFile(await download.path())).toEqual(buffer);
  }
  expect(await page.locator("#name").inputValue()).toBe("Textured panel");
  await page.locator("#name").fill("Retained texture panel");
  await page.locator("#apply").click();
  await page.locator("#undo:enabled").waitFor();
  const edited=Buffer.from(lastOriginal.toString("utf8").replace("'Textured panel'","'Retained texture panel'"));
  const download=async()=>{
   const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
   return readFile(await file.path());
  };
  expect(await download()).toEqual(edited);
  await page.locator("#entity").selectOption("43");
  await page.locator("#type-preview").click();
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Type geometry")&&
   document.querySelector("#status")?.textContent?.includes("Pixel texture"));
  await page.locator("#type-preview").click();
  await page.locator("#draft-save").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  await page.reload();
  await page.locator("#language").selectOption("en");
  await restoreProbeDraft(page);
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Pixel texture"));
  await page.locator("#entity").selectOption("1001");
  expect(await page.locator("#name").inputValue()).toBe("Retained texture panel");
  expect(await download()).toEqual(edited);
  await page.locator("#inspect-geometry").click();
  await page.locator("#placement-x").fill("12");
  await page.locator("#placement-apply").click();
  const moved=Buffer.from(edited.toString("utf8").replace("#1005=IFCCARTESIANPOINT((0.,0.,0.));","#1005=IFCCARTESIANPOINT((12.,0.,0.));"));
  expect(await download()).toEqual(moved);
  expect(await page.locator("#status").textContent()).toContain("Pixel texture");
  await page.locator("#undo").click();
  expect(await download()).toEqual(edited);
  expect(await page.locator("#status").textContent()).toContain("Pixel texture");
  await page.locator("#file").setInputFiles(vector.fixture);
  if(await page.locator("#replace-model").isVisible())await page.locator("#replace-model-confirm").click();
  await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("tessellation-with-pixel-texture.ifc"));
  await page.locator("#entity").selectOption("43");
  await page.locator("#type-preview").click();
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Type geometry"));
  expect(await page.locator("#status").textContent()).toContain("Pixel texture");
  const official=await readFile(vector.fixture);
  expect(await download()).toEqual(official);
  const restricted=Buffer.from(official.toString("utf8").replace("IFCPIXELTEXTURE(.T.,.T.,","IFCPIXELTEXTURE(.F.,.T.,"));
  expect(restricted.equals(official)).toBe(false);
  await page.locator("#file").setInputFiles({name:"nonrepeating-scaled-texture.ifc",mimeType:"application/x-ifc",buffer:restricted});
  await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("nonrepeating-scaled-texture.ifc"));
  await page.locator("#entity").selectOption("43");
  await page.locator("#type-preview").click();
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Type geometry"));
  expect(await page.locator("#status").textContent()).toContain("Texture transform unsupported");
  expect(await download()).toEqual(restricted);
 }finally{await browser.close();await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},100000);
