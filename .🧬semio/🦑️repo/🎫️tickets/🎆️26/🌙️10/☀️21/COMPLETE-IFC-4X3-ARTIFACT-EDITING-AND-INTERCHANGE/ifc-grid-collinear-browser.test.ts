import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
type XY=[number,number];

test("official straight grid retains axes and exact native bytes with a collinear intermediate point",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const original=await readFile(fixture,"utf8");
 const before="#111= IFCPOLYLINE((#103,#107));";
 expect(original.split(before)).toHaveLength(2);
 expect(original).not.toContain("#3000=");
 const derivative=original.replace(before,"#3000= IFCCARTESIANPOINT((11500.,0.));\n#111= IFCPOLYLINE((#103,#3000,#107));");
 const {origin,server}=await serveStaticSite(directory);
 const browser=await chromium.launch();
 try{
  let referencePixels:number[]|undefined;
  for(const [name,text] of [["original",original],["collinear",derivative]]){
   const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});
   page.setDefaultTimeout(10000);
   try{
    await page.addInitScript(()=>{
     const p=CanvasRenderingContext2D.prototype,{stroke,moveTo,lineTo,clearRect}=p;
     const state=window as Window&{gridLines?:[XY,XY][]};
     let start:XY,finish:XY;
     p.moveTo=function(x,y){if(this.canvas.id==="view")start=[x,y];return moveTo.call(this,x,y)};
     p.lineTo=function(x,y){if(this.canvas.id==="view")finish=[x,y];return lineTo.call(this,x,y)};
     p.stroke=function(path?:Path2D){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")(state.gridLines??=[]).push([start,finish]);return path?stroke.call(this,path):stroke.call(this)};
     p.clearRect=function(x,y,w,h){if(this.canvas.id==="view")state.gridLines=[];return clearRect.call(this,x,y,w,h)};
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:name+".ifc",mimeType:"application/octet-stream",buffer:Buffer.from(text)});
    await page.locator("#reference-axes").click();
    await page.locator("#view-direction").selectOption("top");
    await page.locator("#fit").click();
    await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
    const lines=await page.evaluate(()=>(window as Window&{gridLines?:[XY,XY][]}).gridLines??[]);
    expect(lines).toHaveLength(10);
    await page.locator("#reference-axes").click();
    await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false");
    await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
    const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>Array.from(canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data));
    if(referencePixels)expect(pixels).toEqual(referencePixels);else referencePixels=pixels;
    await page.locator("#reference-axes").click();
    await page.waitForFunction(()=>(window as Window&{gridLines?:[XY,XY][]}).gridLines?.length===10);
    await page.locator("#entity").selectOption("283");
    await page.locator("#isolate").click();
    await page.waitForFunction(()=>document.querySelector("#isolate")?.getAttribute("aria-pressed")==="true");
    await page.waitForFunction(()=>(window as Window&{gridLines?:[XY,XY][]}).gridLines?.length===10);
    await page.locator("#measure").click();
    await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
    const targets=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
     const [segment]=(window as Window&{gridLines?:[XY,XY][]}).gridLines??[];
     const box=canvas.getBoundingClientRect();
     return segment?.map(([x,y])=>({x:box.left+canvas.clientLeft+x*canvas.clientWidth/canvas.width,y:box.top+canvas.clientTop+y*canvas.clientHeight/canvas.height}));
    });
    expect(targets).toHaveLength(2);
    for(const point of targets!){await page.mouse.click(point.x,point.y);await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"))}
    expect(await page.locator("#measure-status").textContent()).toMatch(/23(?:[.,]0+)?\s*m/u);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await download.path())).toEqual(Buffer.from(text));
   }finally{await page.close()}
  }
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
