import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
type XY=[number,number];

test("Fit keeps every authored reference-grid endpoint within the original mixed IFC4.3 view",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const source=await readFile(fixture);
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});
  page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const proto=CanvasRenderingContext2D.prototype,{stroke,moveTo,lineTo,clearRect}=proto;
   const state=window as Window&{gridLines?:[XY,XY][];measureLines?:number};
   let start:XY,finish:XY;
   proto.moveTo=function(x,y){if(this.canvas.id==="view")start=[x,y];return moveTo.call(this,x,y);};
   proto.lineTo=function(x,y){if(this.canvas.id==="view")finish=[x,y];return lineTo.call(this,x,y);};
   proto.stroke=function(path?:Path2D){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")(state.gridLines??=[]).push([start,finish]);if(this.canvas.id==="view"&&this.strokeStyle==="#ffd784")state.measureLines=(state.measureLines??0)+1;return path?stroke.call(this,path):stroke.call(this);};
   proto.clearRect=function(x,y,w,h){if(this.canvas.id==="view")state.gridLines=[];return clearRect.call(this,x,y,w,h);};
  });
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"grid-measure.ifc",mimeType:"application/octet-stream",buffer:source});
  await page.locator("#reference-axes").click();
  await page.locator("#view-direction").selectOption("top");
  await page.locator("#fit").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));

  const raster=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
   const lines=(window as Window&{gridLines?:[XY,XY][]}).gridLines??[];
   return {lines, width:canvas.width, height:canvas.height};
  });
  expect(raster.lines).toHaveLength(10);
  expect(raster.lines.flat().every(([x,y])=>x>raster.width*.03 && x<raster.width*.97 && y>raster.height*.03 && y<raster.height*.97)).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
