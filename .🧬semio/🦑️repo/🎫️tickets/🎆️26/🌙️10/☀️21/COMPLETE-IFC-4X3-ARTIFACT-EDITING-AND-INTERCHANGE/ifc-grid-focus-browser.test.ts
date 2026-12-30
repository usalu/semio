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

test("Focus Selection fits the authored grid after viewport selection",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const source=Buffer.from((await readFile(fixture,"utf8")).replace(bodies,(_,prefix,_shape,suffix)=>prefix+"$"+suffix));
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
  page.setDefaultTimeout(10000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles({name:"grid-select.ifc",mimeType:"application/octet-stream",buffer:source});
  await page.locator("#entity").selectOption("293");
  await page.locator("#reference-axes").click();
  await page.locator("#view-direction").selectOption("top");
  await page.locator("#fit").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const gridPixel=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
   const bounds=canvas.getBoundingClientRect(),data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
   for(let i=0;i<data.length;i+=4)if(data[i]!>210&&data[i+1]!<80&&data[i+2]!>120&&data[i+3]!>200){
    return {x:bounds.left+canvas.clientLeft+(i/4%canvas.width+.5)*canvas.clientWidth/canvas.width,y:bounds.top+canvas.clientTop+(Math.floor(i/4/canvas.width)+.5)*canvas.clientHeight/canvas.height};
   }
  });
  expect(gridPixel).toBeDefined();
  await page.mouse.click(gridPixel!.x,gridPixel!.y);
  expect(await page.locator("#entity").inputValue()).toBe("283");
  const focus=page.locator("#focus-selection");
  expect(await focus.isEnabled()).toBe(true);
  for(let turn=0;turn<5;turn++)await page.locator("#minus").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  const span=()=>page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
   const data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
   let low=canvas.width,high=0;
   for(let i=0;i<data.length;i+=4)if(data[i]!>210&&data[i+1]!<80&&data[i+2]!>120&&data[i+3]!>200){const x=(i/4)%canvas.width;low=Math.min(low,x);high=Math.max(high,x);}
   return high-low;
  });
  const zoomedOut=await span();
  await focus.click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
  expect(await span()).toBeGreaterThan(zoomedOut*1.5);
  await page.locator("#entity").selectOption("293");
  await page.locator("#reference-axes").click();
  await page.waitForFunction(()=>document.querySelector("#download-preview:disabled"));
  await page.mouse.click(gridPixel!.x,gridPixel!.y);
  expect(await page.locator("#entity").inputValue()).toBe("293");
  const download=page.waitForEvent("download");
  await page.locator("#export").click();
  expect((await readFile(await (await download).path())).equals(source)).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
