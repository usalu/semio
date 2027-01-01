/** 🛑 Cancels one real earlier-edition worker read and retries the same retained draft. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium,webkit} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";

test("cancelling scalar draft recheck preserves the pending value and acknowledged material",async()=>{
 const directory=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await readPinnedStandaloneIfcSite(directory,pin);
 const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),original=await Bun.file(fixture).text();
 const materialOnly=original.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Edited concrete');");
 const edited=materialOnly.replace("#54=IFCQUANTITYLENGTH('Depth',$,$,250.);","#54=IFCQUANTITYLENGTH('Depth',$,$,275.E0);");
 expect(materialOnly).not.toBe(original);
 expect(edited).not.toBe(materialOnly);
 const {origin,server}=await serveStaticSite(directory);
 try{
  const browser=await (process.env.IFC_DISTINCT_ENGINE==="webkit"?webkit:chromium).launch();
  try{
   const page=await browser.newPage({acceptDownloads:true});
   page.setDefaultTimeout(10000);
   await page.addInitScript(()=>{
    const trace={hold:false,read:0,terminated:0},owned=new WeakSet<Worker>(),post=Worker.prototype.postMessage,terminate=Worker.prototype.terminate;
    Object.defineProperty(window,"ifcRecheckTrace",{value:trace});
    Worker.prototype.postMessage=function(message:unknown,...args:unknown[]){
     if(trace.hold&&typeof message==="object"&&message!==null&&"kind" in message&&message.kind==="properties"){
      owned.add(this);trace.read++;return;
     }
     Reflect.apply(post,this,[message,...args]);
    };
    Worker.prototype.terminate=function(){
     if(owned.delete(this))trace.terminated++;
     Reflect.apply(terminate,this,[]);
    };
   });
   await page.goto(origin);
   await page.locator("#language").selectOption("en");
   await page.locator("#editor").waitFor();
   await page.locator("#file:enabled").setInputFiles(fixture);
   await page.locator("#entity-search:enabled").fill("44");
   await page.locator('#entity option[value="44"]').waitFor({state:"attached"});
   await page.locator("#entity").selectOption("44");
   await page.locator("#inspect-properties").click();
   await page.locator('#property-selector option[value="o:57:56:54"]').waitFor({state:"attached"});
   await page.locator("#property-selector").selectOption("o:57:56:54");
   await page.locator("#earlier-property-check").click();
   await page.locator("#property-apply:enabled").waitFor();
   const field=page.locator("#property-number"),recheck=page.getByRole("button",{name:"Recheck retained draft",exact:true});
   await field.fill("275");
   await page.locator("#inspect-materials").click();
   await page.locator('#material-rows button[data-material-id="52"]').waitFor();
   await page.locator("#material-create-title").click();
   await page.locator("#material-create-name").fill("Edited concrete");
   await page.locator("#material-create-apply").click();
   await recheck.waitFor();
   await page.evaluate(()=>{Reflect.get(window,"ifcRecheckTrace").hold=true;});
   await recheck.click();
   await page.waitForFunction(()=>Reflect.get(window,"ifcRecheckTrace").read===1);
   await page.getByRole("button",{name:"Cancel property operation",exact:true}).click();
   await page.waitForFunction(()=>Reflect.get(window,"ifcRecheckTrace").terminated===1);
   expect(await field.inputValue()).toBe("275");
   expect(await page.locator("#property-apply").isDisabled()).toBe(true);
   expect(await recheck.isEnabled()).toBe(true);
   expect((await exactExport(page)).toString()).toBe(materialOnly);
   await page.evaluate(()=>{Reflect.get(window,"ifcRecheckTrace").hold=false;});
   await recheck.click();
   await page.locator("#property-apply:enabled").waitFor();
   await page.locator("#property-apply").click();
   await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("Property updated"));
   expect((await exactExport(page)).toString()).toBe(edited);
  }finally{await browser.close();}
 }finally{await closeStaticSite(server);}
 await readPinnedStandaloneIfcSite(directory,pin);
},65000);
