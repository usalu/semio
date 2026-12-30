import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const dir=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("repeated clean grid imports record readiness and browser failures",async()=>{
 expect((await inspectStandaloneIfcPages(dir)).sha256).toBe(pin);
 const source=await readFile(fixture),{server,origin}=await serveStaticSite(dir),browser=await chromium.launch();
 try{
  for(let i=0;i<5;i++){
   const context=await browser.newContext({viewport:{width:1250,height:950}}),page=await context.newPage(),errors:string[]=[];
   page.on("pageerror",error=>errors.push("pageerror: "+error.message));
   page.on("requestfailed",request=>errors.push("requestfailed: "+request.url()+" "+request.failure()?.errorText));
   try{
    await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
    const ready=await page.locator("#file").evaluate((element:HTMLInputElement)=>({disabled:element.disabled,handler:typeof element.onchange,loader:document.querySelector("#loader-status")?.textContent}));
    const start=performance.now();
    await page.locator("#file").setInputFiles({name:"grid.ifc",mimeType:"application/octet-stream",buffer:source});
    try{await page.locator("#entity").selectOption("293",{timeout:15000})}
    catch(error){
     console.log("failure",JSON.stringify({iteration:i,errors,state:await page.evaluate(()=>({status:[...document.querySelectorAll('[role="status"]')].map(e=>({id:e.id,text:e.textContent})).filter(e=>e.text),entity:(document.querySelector("#entity") as HTMLSelectElement)?.outerHTML,loader:document.querySelector("#loader-status")?.textContent}))}));
     throw error;
    }
    const elapsed=performance.now()-start;
    console.log("import",JSON.stringify({iteration:i,ready,elapsedMs:elapsed,errors}));
    expect(ready).toMatchObject({disabled:false,handler:"function"});expect(errors).toEqual([]);
   }finally{await context.close()}
  }
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
