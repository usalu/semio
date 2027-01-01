/** 🌐 Verifies real worker bootstrap and native exact exports across all IFC editions. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit} from "playwright";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

test("the dedicated worker opens IFC4.3 before loading earlier IFC editing",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST!;
 await readPinnedStandaloneIfcSite(directory,pin);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({acceptDownloads:true,serviceWorkers:"block"});
   await page.addInitScript(()=>{
    const WorkerType=window.Worker,workerReplies:string[]=[];
    Object.defineProperty(window,"ifcEditionWorkerReplies",{value:workerReplies});
    window.Worker=class extends WorkerType{
     constructor(...args:ConstructorParameters<typeof Worker>){
      super(...args);
      this.addEventListener("message",event=>{if(typeof event.data?.kind==="string")workerReplies.push(event.data.kind);});
     }
    } as typeof Worker;
   });
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor:visible").waitFor();
   const open=async(name:string,buffer:Buffer)=>{
    await page.locator("#file:enabled").setInputFiles({name,buffer,mimeType:"application/x-ifc"});
    await page.waitForFunction(value=>document.querySelector("#document-filename")?.textContent?.includes(value),name);
    expect(await exactExport(page)).toEqual(buffer);
   };
   await open("native-worker.ifc",Buffer.from(await Bun.file(resolve(directory,"wall.ifc")).arrayBuffer()));
   const replies=()=>page.evaluate(()=>Reflect.get(window,"ifcEditionWorkerReplies") as string[]);
   expect((await replies()).some(kind=>kind==="ifc4x3-complete"||kind==="ifc4x3-preview")).toBe(true);
   expect((await replies()).includes("opened")).toBe(false);
   for(const [index,edition] of (["IFC4","IFC2X3"] as const).entries()){
    await open(edition+"-worker.ifc",Buffer.from(await makeFixture(edition)));
    expect((await replies()).filter(kind=>kind==="opened")).toHaveLength(index+1);
   }
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},85000);
