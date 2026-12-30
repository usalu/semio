import assert from "node:assert/strict";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {chromium, type Page} from "playwright";
import {browserArgs} from "../🔬️raster-check-driver.ts";
import {serveStaticSite} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import {boot} from "./raster-archive-gate.ts";
import {emptyExample,exportPixels,waitForImport} from "./raster-release-browser.ts";
import {verifyRasterPenPressureV1} from "./raster-pen-pressure-gate.ts";

/** 🖊️ Runs only the opt-in packed React pen-pressure witness. */
export async function verifyPackedPenPressureV1(folder:string):Promise<void>{
 const {server,origin}=await serveStaticSite(resolve(folder));
 try{const browser=await chromium.launch({headless:true,args:browserArgs});
  try{const context=await browser.newContext({locale:"en-US",viewport:{width:1600,height:1050},acceptDownloads:true});
   try{await context.addInitScript({path:fileURLToPath(new URL("acceptance-harness.js",import.meta.url))});const page=await context.newPage(),errors:string[]=[];page.on("pageerror",error=>errors.push(error.message));await boot(page,origin);
    const menu=async(page:Page,group:string,label:string)=>{const result=await page.evaluate(([group,label])=>(window as any).__h.menu(group,label),[group,label]);assert.equal(result,"ok",label);};
    await verifyRasterPenPressureV1(page,{emptyExample,exportPixels,waitForImport,menu});
    const health=await page.evaluate("window.__h.faults()") as {stopped:boolean;log:string[]};assert.equal(health.stopped,false);assert.deepEqual(health.log,[]);assert.deepEqual(errors,[]);
   }finally{await context.close();}
  }finally{await browser.close();}
 }finally{server.closeAllConnections();server.close();}
}
if(import.meta.main){const [folder,...rest]=process.argv.slice(2);if(!folder||rest.length)throw Error("Provide exactly one packed Raster site folder");await verifyPackedPenPressureV1(folder);}
