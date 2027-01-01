/** 🌐 Checks visible native import transfer progress and cancellation in both editor languages. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
import languages from "./ifc-snapshot-transfer-progress-cases.json";

test("native snapshot transfer reports its own phase and cancelling keeps the initial IFC",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 const files=await readPinnedStandaloneIfcSite(directory,pin),input=files.get("wall.ifc")!;
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   for(const text of languages){
    const page=await browser.newPage({acceptDownloads:true,serviceWorkers:"block"});
    try{
     const errors:string[]=[];
     page.on("pageerror",error=>errors.push(error.message));
     await page.addInitScript(()=>{
      const stats={hold:false,planning:0,held:0},post=Worker.prototype.postMessage;
      Object.defineProperty(window,"ifcTransferStats",{value:stats});
      const NativeWorker=window.Worker;
      window.Worker=class extends NativeWorker{
       constructor(...args:ConstructorParameters<typeof Worker>){
        super(...args);
        this.addEventListener("message",({data})=>{
         if(stats.hold&&data.kind==="progress"&&data.phase==="snapshot-planning")stats.planning++;
        });
       }
       postMessage(message:unknown,options?:Transferable[]|StructuredSerializeOptions){
        if(stats.hold&&message&&typeof message==="object"&&"kind" in message&&message.kind==="ifc4x3-ack"&&"sequence" in message&&message.sequence===0){stats.held++;return;}
        Reflect.apply(post,this,options===undefined?[message]:[message,options]);
       }
      };
     });
     await page.goto(origin);
     await page.locator("#language").selectOption(text.language);
     await page.locator("#editor:visible").waitFor();
     const open=(name:string)=>page.locator("#file:enabled").setInputFiles({name,buffer:input,mimeType:"application/x-ifc"});
     await open("original.ifc");
     await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent?.includes("original.ifc"),undefined,{timeout:10000}).catch(async cause=>{
      throw Error(text.language+" original IFC "+await page.locator("#status").textContent()+" "+errors.join(" / "),{cause});
     });
     await page.evaluate(()=>{Reflect.get(window,"ifcTransferStats").hold=true;});
     await open("cancelled.ifc");
     await page.waitForFunction(()=>Reflect.get(window,"ifcTransferStats").held===1,undefined,{timeout:8000});
     expect(await page.locator("#status").textContent()).toContain(text.receiving);
     expect(await page.evaluate(()=>Reflect.get(window,"ifcTransferStats").planning)).toBeGreaterThan(0);
     await page.locator("#cancel:enabled").click();
     await page.waitForFunction(value=>document.querySelector("#status")?.textContent?.includes(value),text.cancelled);
     expect(await page.locator("#document-filename").textContent()).toContain("original.ifc");
     expect(await exactExport(page)).toEqual(input);
    }finally{await page.close();}
   }
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
