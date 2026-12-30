import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/native-factor-a")),pin=process.env.IFC_POC_TEST_MANIFEST??"a8158df65e9f3e4d3ac9826f680ed54590de2797c411bee7e6f56ea88dd63b46";
const terrain=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("native batch worker, failed import and cancellation keep the previous document",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const {origin,server}=await serveStaticSite(dir),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});page.setDefaultTimeout(20000);
  await page.addInitScript(()=>{
   const post=Worker.prototype.postMessage,w=window as any;w.__geometryOnly={requests:0,terminals:0,withSnapshot:0,headers:0,batches:0};
   Worker.prototype.postMessage=function(data:unknown,...rest:unknown[]){
    if(data&&typeof data==="object"&&(data as any).kind==="ifc4x3-preview"){
     w.__geometryOnly.requests++;this.addEventListener("message",({data}:MessageEvent)=>{if(data?.kind==="ifc4x3-header")w.__geometryOnly.headers++;if(data?.kind==="ifc4x3-batch")w.__geometryOnly.batches++;if(data?.kind==="ifc4x3-complete"){w.__geometryOnly.terminals++;if(Object.hasOwn(data,"snapshot"))w.__geometryOnly.withSnapshot++}});
    }
    return Reflect.apply(post,this,[data,...rest]);
   };
  });
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#sample").click();await page.locator("#entity:enabled").waitFor();await page.locator("#download-preview:enabled").waitFor();
  expect(await page.evaluate(()=>(window as any).__geometryOnly)).toEqual({requests:1,terminals:1,withSnapshot:0,headers:1,batches:1});
  const save=async()=>{const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile(await file.path())};
  const original=await save(),bad=Buffer.from(original.toString().replace("END-ISO-10303-21;","BROKEN;"));
  expect(bad.equals(original)).toBe(false);
  await page.locator("#file").setInputFiles({name:"invalid.ifc",mimeType:"application/octet-stream",buffer:bad});
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Could not complete the IFC operation"));
  console.log("invalidStatus",await page.locator("#status").textContent());
  await page.locator("#export:enabled").waitFor();expect(await save()).toEqual(original);
  const old=await page.evaluate(()=>(window as any).__geometryOnly.requests);
  await page.locator("#file").setInputFiles(terrain);
  await page.waitForFunction(n=>(window as any).__geometryOnly.requests>n,old);
  await page.locator("#cancel:enabled").click();
  await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Cancelled"));
  await page.locator("#export:enabled").waitFor();expect(await save()).toEqual(original);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
