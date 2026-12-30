import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import cases from "./ifc-grid-labels-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("ground plan labels paint the IFCGRID's authored axis tags",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1250,height:950}});
  page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const prototype=CanvasRenderingContext2D.prototype,fill=prototype.fillText,clear=prototype.clearRect;
   const state=window as Window&{gridLabels?:string[]};
   prototype.fillText=function(text,x,y,width){if(this.canvas.id==="view")(state.gridLabels??=[]).push(text);return width===undefined?fill.call(this,text,x,y):fill.call(this,text,x,y,width);};
   prototype.clearRect=function(x,y,w,h){if(this.canvas.id==="view")state.gridLabels=[];return clear.call(this,x,y,w,h);};
  });
  const labels=()=>page.evaluate(async()=>{await new Promise<void>(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done())));return ((window as Window&{gridLabels?:string[]}).gridLabels??[]).slice().sort();});
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles(fixture);
  await page.locator("#view-direction").selectOption("top");
  await page.locator("#fit").click();
  expect(await labels()).toEqual([]);
  await page.locator("#reference-axes").click();
  await page.waitForFunction(()=>document.querySelector("#reference-axes:not(:disabled)")?.getAttribute("aria-pressed")==="true");
  const painted=await labels();
  expect(painted).toEqual(cases.map(axis=>axis.tag).sort());
  await page.locator("#section-enabled").check();
  expect(await labels()).toEqual([]);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
