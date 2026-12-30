import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const bodies=/(^#(\d+)= IFC(?:COLUMN|BEAM)\(.*?,#\d+,)(#\d+)(,\$,\$\);\r?$)/gmu;

test("hiding the last visible body retains the explicitly shown grid",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const text=await readFile(fixture,"utf8"),matches=[...text.matchAll(bodies)];
 expect(matches.length).toBe(35);expect(matches.some(m=>m[2]==="293")).toBe(true);
 const source=Buffer.from(text.replace(bodies,(line,a,id,_shape,d)=>id==="293"?line:a+"$"+d));
 const {server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});page.setDefaultTimeout(15000);
  await page.addInitScript(()=>{const p=CanvasRenderingContext2D.prototype,{stroke,clearRect,moveTo,lineTo}=p,w=window as any;let start:number[],end:number[];w.axes=0;w.segments=[];p.moveTo=function(x,y){if(this.canvas.id==="view")start=[x,y];return moveTo.call(this,x,y)};p.lineTo=function(x,y){if(this.canvas.id==="view")end=[x,y];return lineTo.call(this,x,y)};p.stroke=function(path?:Path2D){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97"){w.axes++;w.segments.push([start,end])}return path?stroke.call(this,path):stroke.call(this)};p.clearRect=function(x,y,wid,hei){if(this.canvas.id==="view"){w.axes=0;w.segments=[]}return clearRect.call(this,x,y,wid,hei)}});
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"one-body-grid.ifc",mimeType:"application/octet-stream",buffer:source});
  await page.locator("#entity").selectOption("293");await page.locator("#reference-axes").click();
  await page.locator("#view-direction").selectOption("top");await page.locator("#fit").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  expect(await page.evaluate(()=>(window as any).axes)).toBe(10);
  const originalSegments=await page.evaluate(()=>(window as any).segments);
  await page.locator("#hide-selection").click();
  await page.waitForFunction(()=>document.querySelector("#hide-selection")?.getAttribute("aria-pressed")==="true");
  await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
  expect(await page.evaluate(()=>(window as any).axes)).toBe(10);
  expect(await page.locator("#download-preview").isEnabled()).toBe(true);
  expect(await page.evaluate(()=>(window as any).segments)).toEqual(originalSegments);
  expect(await page.locator("#measure").isEnabled()).toBe(true);
  await page.locator("#measure").click();await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const targets=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
   const [segment]=(window as any).segments as number[][][];
   const box=canvas.getBoundingClientRect();
   return segment!.map(([x,y])=>({x:box.left+canvas.clientLeft+x!*canvas.clientWidth/canvas.width,y:box.top+canvas.clientTop+y!*canvas.clientHeight/canvas.height}));
  });
  for(const point of targets){await page.mouse.click(point.x,point.y);await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"))}
  expect(await page.locator("#measure-status").textContent()).toMatch(/23(?:[.,]0+)?\s*m/u);
  await page.locator("#reference-axes").click();
  await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false");
  expect(await page.locator("#measure").getAttribute("aria-pressed")).toBe("false");
  expect(await page.locator("#measure").isDisabled()).toBe(true);
  expect(await page.locator("#download-preview").isDisabled()).toBe(true);
  expect(await page.locator("#reference-axes").isEnabled()).toBe(true);
  await page.locator("#reference-axes").click();
  await page.waitForFunction(()=>(window as any).axes===10&&!!document.querySelector("#download-preview:not(:disabled)"));
  expect(await page.locator("#measure").isEnabled()).toBe(true);
  await page.locator("#entity").selectOption("283");expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
  await page.locator("#focus-selection").click();await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile(await download.path())).toEqual(source);
  await page.locator("#hide-selection").click();
  await page.waitForFunction(()=>document.querySelector("#hide-selection")?.getAttribute("aria-pressed")==="true");
  await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
  expect(await page.evaluate(()=>(window as any).axes)).toBe(0);
  expect(await page.locator("#download-preview").isDisabled()).toBe(true);
  expect(await page.locator("#show-hidden").isEnabled()).toBe(true);
  await page.locator("#show-hidden").click();await page.waitForFunction(()=>(window as any).axes===10);
  await page.locator("#entity").selectOption("293");
  expect(await page.locator("#hide-selection").getAttribute("aria-pressed")).toBe("false");
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
