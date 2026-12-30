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
const bodies=/(^#\d+= IFC(?:COLUMN|BEAM)\(.*?,#\d+,)(#\d+)(,\$,\$\);\r?$)/gmu;
type XY=[number,number];

test("measure along the original IFC4.3 grid in metres without body meshes",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const source=Buffer.from((await readFile(fixture,"utf8")).replace(bodies,(_,prefix,_shape,suffix)=>prefix+"$"+suffix));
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
  const measure=page.locator("#measure");
  expect(await measure.isEnabled()).toBe(true);
  await measure.click();
  const waitForFrame=()=>page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  await waitForFrame();
  const targets=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
   const [segment]=(window as Window&{gridLines?:[XY,XY][]}).gridLines??[];
   const box=canvas.getBoundingClientRect();
   return segment?.map(([x,y])=>({x:box.left+canvas.clientLeft+x*canvas.clientWidth/canvas.width,y:box.top+canvas.clientTop+y*canvas.clientHeight/canvas.height}));
  });
  expect(targets).toHaveLength(2);
  for(const point of targets!){
   await page.mouse.click(point.x,point.y);
   await waitForFrame();
  }
  const label=await page.locator("#measure-status").textContent();
  expect(await page.evaluate(()=>((window as Window&{measureLines?:number}).measureLines??0)>0)).toBe(true);
  expect(label).toMatch(/23(?:[.,]0+)?\s*m/u);
  await page.locator("#reference-axes").click();
  expect(await measure.isDisabled()).toBe(true);
  expect(await measure.getAttribute("aria-pressed")).toBe("false");
  const download=page.waitForEvent("download");
  await page.locator("#export").click();
  expect((await readFile(await (await download).path())).equals(source)).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
