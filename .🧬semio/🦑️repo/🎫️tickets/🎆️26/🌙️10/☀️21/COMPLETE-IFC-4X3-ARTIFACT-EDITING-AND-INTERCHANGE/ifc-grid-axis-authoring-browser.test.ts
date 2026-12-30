import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import cases from "./ifc-grid-axis-authoring-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("rename only one authored IFC4.3 grid axis and undo to exact source",async()=>{
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
 const original=await Bun.file(fixture).text();
 const {origin,server}=await serveStaticSite(directory);
 let browser:Browser|undefined;
 try{
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:1200,height:950},acceptDownloads:true});
  page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{
   const context=CanvasRenderingContext2D.prototype,{clearRect,fillText}=context;
   const state=window as Window&{gridTags?:string[]};
   context.clearRect=function(x,y,w,h){if(this.canvas.id==="view")state.gridTags=[];return clearRect.call(this,x,y,w,h);};
   context.fillText=function(text,x,y,max){if(this.canvas.id==="view"&&this.fillStyle==="#2b1539")(state.gridTags??=[]).push(text);return max===undefined?fillText.call(this,text,x,y):fillText.call(this,text,x,y,max);};
  });
  const visibleTag=(label:string)=>page.waitForFunction(tag=>(window as Window&{gridTags?:string[]}).gridTags?.includes(tag),label);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles(fixture);
  await page.locator("#entity").selectOption(String(cases.grid));
  await page.locator("#reference-axes").click();
  await page.locator("#view-direction").selectOption("top");
  await page.locator("#fit").click();
  await visibleTag(cases.previous);
  await page.getByRole("button",{name:"Inspect grid axes",exact:true}).click({timeout:2000});
  const axis=page.getByRole("combobox",{name:"Grid axis",exact:true});
  await axis.selectOption(String(cases.axis));
  const tag=page.getByRole("textbox",{name:"Axis tag",exact:true});
  expect(await tag.inputValue()).toBe(cases.previous);
  await tag.fill(cases.proposed);
  await page.locator("#entity").selectOption("293");
  await page.locator("#diagnostic-navigation-keep").click();
  expect(await tag.inputValue()).toBe(cases.proposed);
  await page.getByRole("button",{name:"Apply axis tag",exact:true}).click();
  await visibleTag(cases.proposed);
  await page.locator("#undo:not(:disabled)").waitFor();
  expect(await tag.inputValue()).toBe(cases.proposed);
  const download=async()=>{
   const transfer=page.waitForEvent("download");
   await page.locator("#export").click();
   return Bun.file(await (await transfer).path()).text();
  };
  const expected=original.replace(cases.recordBefore,cases.recordAfter);
  expect(expected).not.toBe(original);
  const edited=await download();
  expect(edited===expected).toBe(true);
  await Bun.write(new URL("./🗑️generated/grid-axis-tag-browser.ifc",import.meta.url),edited);
  await page.locator("#undo").click();
  await page.locator("#redo:not(:disabled)").waitFor();
  await visibleTag(cases.previous);
  expect(await tag.inputValue()).toBe(cases.previous);
  expect((await download())===original).toBe(true);
  await page.locator("#redo").click();
  await visibleTag(cases.proposed);
  expect((await download())===expected).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server);}
},60000);
