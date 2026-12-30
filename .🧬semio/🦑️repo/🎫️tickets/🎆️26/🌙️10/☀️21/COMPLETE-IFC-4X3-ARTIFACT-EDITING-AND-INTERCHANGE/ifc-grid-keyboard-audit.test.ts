import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const bodies=/(^#\d+= IFC(?:COLUMN|BEAM)\(.*?,#\d+,)(#\d+)(,\$,\$\);\r?$)/gmu;
type XY=[number,number];
test("keyboard grid measurement offers a centered reticle and announces the target on narrow viewport",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const text=await readFile(fixture,"utf8"), matches=[...text.matchAll(bodies)];expect(matches.length).toBe(35);
 const source=Buffer.from(text.replace(bodies,(_,a,_b,c)=>a+"$"+c));
 const {server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:390,height:844},acceptDownloads:true});page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const p=CanvasRenderingContext2D.prototype,{stroke,moveTo,lineTo,clearRect}=p;
   const state=window as Window&{gridLines?:[XY,XY][],reticle?:[XY,XY][]};let start:XY,finish:XY;
   p.moveTo=function(x,y){if(this.canvas.id==="view")start=[x,y];return moveTo.call(this,x,y)};
   p.lineTo=function(x,y){if(this.canvas.id==="view")finish=[x,y];return lineTo.call(this,x,y)};
   p.stroke=function(path?:Path2D){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")(state.gridLines??=[]).push([start,finish]);if(this.canvas.id==="view"&&this.strokeStyle==="#f4f9ff")(state.reticle??=[]).push([start,finish]);return path?stroke.call(this,path):stroke.call(this)};
   p.clearRect=function(x,y,w,h){if(this.canvas.id==="view"){state.gridLines=[];state.reticle=[]}return clearRect.call(this,x,y,w,h)};
  });
  await page.goto(origin);await page.locator("#language").selectOption("de");await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"grid-only.ifc",mimeType:"application/octet-stream",buffer:source});
  await page.locator("#reference-axes").click();await page.locator("#view-direction").selectOption("top");await page.locator("#fit").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const button=page.locator("#measure"),view=page.locator("#view");
  expect(await button.getAttribute("aria-describedby")).toBe("measure-notice");
  expect(await page.locator("#measure-notice").textContent()).toContain("Rasterlinien");
  await button.focus();await button.press("Space");await view.focus();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const first=await page.evaluate(()=>({lines:(window as Window&{gridLines?:[XY,XY][]}).gridLines,reticle:(window as Window&{reticle?:[XY,XY][]}).reticle,width:(document.querySelector("#view") as HTMLCanvasElement).width,height:(document.querySelector("#view") as HTMLCanvasElement).height,description:document.querySelector("#view")?.getAttribute("aria-describedby")}));
  console.log("before",JSON.stringify(first));
  expect(first.lines).toHaveLength(10);expect(first.reticle?.length).toBeGreaterThan(0);
  expect(first.reticle?.[0]?.[1]).toEqual([first.width/2,first.height/2+6]);
  await view.press("Enter");
  console.log("center",await page.locator("#measure-status").textContent());
  for(let i=0;i<3;i++){await view.press("Shift+ArrowLeft");await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"))}
  const after=await page.evaluate(()=>(window as Window&{gridLines?:[XY,XY][]}).gridLines);
  expect(after).not.toEqual(first.lines);
  await view.press("Enter");
  await page.waitForFunction(()=>document.querySelector("#measure-status")?.textContent?.includes("Zweiten Punkt wählen"));
  for(let i=0;i<2;i++){await view.press("Shift+ArrowUp");await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"))}
  await view.press("Enter");
  await page.waitForFunction(()=>/\d.*m/u.test(document.querySelector("#measure-status")?.textContent??""));
  expect(await page.locator("#measure-status").textContent()).toMatch(/\d.*m/u);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(390);
  expect(await page.locator("#measure-keyboard").textContent()).toMatch(/Umschalt.*Pfeil/u);
  await page.locator("#language").selectOption("en");
  expect(await page.locator("#measure-keyboard").textContent()).toMatch(/Shift.*arrow/u);
  expect(await page.locator("#measure-status").textContent()).toMatch(/\d.*m/u);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(390);
  await view.focus();
  await view.press("Escape");expect(await button.getAttribute("aria-pressed")).toBe("false");expect(await button.evaluate(el=>el===document.activeElement)).toBe(true);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
