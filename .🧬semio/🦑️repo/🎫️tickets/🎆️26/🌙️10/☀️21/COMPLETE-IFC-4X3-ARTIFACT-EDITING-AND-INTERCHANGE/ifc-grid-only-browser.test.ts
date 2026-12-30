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

test("show and fit independently authored grid lines when the file has no body meshes",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const original=await readFile(fixture,"utf8"),matches=[...original.matchAll(bodies)];
 expect(matches.length).toBe(35);
 const source=Buffer.from(original.replace(bodies,(_,prefix,_shape,suffix)=>prefix+"$"+suffix));
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
  page.setDefaultTimeout(15000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"grid-only.ifc",mimeType:"application/octet-stream",buffer:source});
  await page.waitForFunction(()=>!(document.querySelector("#export") as HTMLButtonElement).disabled);
  expect(await page.locator("#section-controls").isHidden()).toBe(true);
  const axes=page.locator("#reference-axes");
  expect(await axes.isEnabled()).toBe(true);
  await axes.click();
  await page.waitForFunction(()=>document.querySelector("#reference-axes:not(:disabled)")?.getAttribute("aria-pressed")==="true");
  expect(await page.locator("#status").textContent()).toContain("Reference grid visible");
  await page.locator("#language").selectOption("de");
  expect(await page.locator("#status").textContent()).toContain("Referenzraster sichtbar");
  expect(await axes.getAttribute("aria-pressed")).toBe("true");
  await page.locator("#view-direction").selectOption("top");
  await page.locator("#fit").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const span=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
   const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
   let low=width,high=0,count=0;
   for(let i=0;i<data.length;i+=4)if(data[i]!>210&&data[i+1]!<80&&data[i+2]!>120&&data[i+3]!>200){const x=(i/4)%width;low=Math.min(low,x);high=Math.max(high,x);count++;}
   return {span:(high-low)/width,count};
  });
  expect(span.span).toBeGreaterThan(.30);
  expect(span.count).toBeGreaterThan(300);
  const png=page.waitForEvent("download");
  await page.locator("#download-preview").click();
  expect((await readFile(await (await png).path())).subarray(0,8)).toEqual(Buffer.from([137,80,78,71,13,10,26,10]));
  const native=page.waitForEvent("download");
  await page.locator("#export").click();
  const nativeBytes=await readFile(await (await native).path());
  expect(nativeBytes.equals(source)).toBe(true);
  if(process.env.IFC_GRID_ONLY_RETAIN==="1")await Bun.write(resolve(import.meta.dirname,"🗑️generated/ifc-grid-only-native.ifc"),nativeBytes);
  await axes.click();
  await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false");
  expect(await page.locator("#download-preview").isDisabled()).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
