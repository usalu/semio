import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
import cases from "./ifc-grid-axes-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/grid-axes-a"));
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("official IFCGRID shows all authored grid lines on demand and preserves the native file",async()=>{
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
  page.setDefaultTimeout(10000);
  const errors:string[]=[];
  page.on("pageerror",error=>errors.push(String(error)));
  await page.addInitScript(()=>{
   const prototype=CanvasRenderingContext2D.prototype,stroke=prototype.stroke,clear=prototype.clearRect;
   const state=window as Window&{axisStrokes?:number};
   prototype.stroke=function(path?:Path2D){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")state.axisStrokes=(state.axisStrokes??0)+1;return path?stroke.call(this,path):stroke.call(this);};
   prototype.clearRect=function(x,y,w,h){if(this.canvas.id==="view")state.axisStrokes=0;return clear.call(this,x,y,w,h);};
  });
  const strokes=()=>page.evaluate(async()=>{await new Promise<void>(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done())));return (window as Window&{axisStrokes?:number}).axisStrokes??0;});
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles(fixture);
  await page.locator("#cancel").waitFor({state:"hidden"});
  await page.locator("#view-direction").selectOption("top");
  await page.locator("#fit").click();
  const axes=page.locator("#reference-axes");
  expect(await axes.getAttribute("aria-pressed")).toBe("false");
  expect(await strokes()).toBe(0);
  expect(await axes.isEnabled()).toBe(true);
  await axes.click();
  await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="true");
  expect(await strokes()).toBe(cases.segments.length);
  await page.locator("#section-enabled").check();
  await page.waitForFunction(()=>document.querySelector("#reference-axes")?.matches(":disabled"));
  expect(await strokes()).toBe(0);
  await page.locator("#section-enabled").uncheck();
  expect(await strokes()).toBe(cases.segments.length);
  const download=page.waitForEvent("download");
  await page.locator("#export").click();
  expect((await readFile(await (await download).path())).equals(await readFile(fixture))).toBe(true);
  expect(errors).toEqual([]);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
