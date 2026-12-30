/** 📶 Verifies IFC4 material editing and native history across a short network interruption. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const [directory,pin]=process.argv.slice(2);
await readPinnedStandaloneIfcSite(directory,pin);
const input=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🧊️boolean/🧪️tests/official-bath.ifc");
const original=await readFile(input),edited=Buffer.from(original.toString().replace("#212= IFCMATERIAL('Ceramic',$,$);","#212= IFCMATERIAL('Porcelain',$,$);"));
assert.notDeepEqual(edited,original);
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
try{
  const context=await browser.newContext({acceptDownloads:true});
  const page=await context.newPage();
  page.setDefaultTimeout(7500);
  const network:string[]=[];
  page.on("requestfailed",request=>network.push(request.url()+" "+request.failure()?.errorText));
  page.on("pageerror",error=>network.push("page "+error.message));
  page.on("worker",worker=>network.push("worker "+worker.url()));
  await page.addInitScript(()=>{
    const state=window as any;state.exportAudit=[];
    const create=URL.createObjectURL,post=Worker.prototype.postMessage;
    URL.createObjectURL=function(value){state.exportAudit.push(["blob",value.size,value.type]);return create.call(this,value);};
    Worker.prototype.postMessage=function(message,...args){state.exportAudit.push(["request",message.kind]);return Reflect.apply(post,this,[message,...args]);};
    document.addEventListener("click",event=>{const target=event.target as HTMLElement;if(target.id==="export"||target.tagName==="A")state.exportAudit.push(["click",target.id||target.tagName]);},true);
  });
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#file:visible").setInputFiles(input);
  await page.locator("#entity-search:enabled").fill("214");
  await page.locator('#entity option[value="214"]').waitFor({state:"attached"});
  await page.locator("#entity").selectOption("214");
  await page.locator("#inspect-materials").press("Enter");
  await page.locator('#material-rows button[data-material-id="212"]').waitFor({state:"visible"});
  await page.locator("#material-create-title").click();
  const download=async(expected:Buffer)=>{
    await page.locator("#export:enabled").waitFor();
    let asset;
    try{[asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);}
    catch(error){console.log(JSON.stringify({network,state:await page.evaluate(()=>({status:document.querySelector("#status")?.textContent,draft:document.querySelector("#draft-status")?.textContent,audit:(window as any).exportAudit,online:navigator.onLine}))}));throw error;}
    assert.deepEqual(await readFile(await asset.path()),expected);
  };
  await context.setOffline(true);
  await page.waitForFunction(()=>!navigator.onLine);
  const start=performance.now();
  await page.locator("#material-create-name").fill("Porcelain");
  await page.locator("#material-create-apply").press("Enter");
  await page.locator("#undo:enabled").waitFor();
  await download(edited);
  await page.locator("#undo").press("Enter");
  await page.locator("#redo:enabled").waitFor();
  await download(original);
  await page.locator("#redo").press("Enter");
  await page.locator("#redo:disabled").waitFor();
  await download(edited);
  await page.locator("#draft-save:enabled").press("Enter");
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  await new Promise(resolve=>setTimeout(resolve,Math.max(0,5000-(performance.now()-start))));
  assert.equal(await page.evaluate(()=>navigator.onLine),false);
  const offlineMs=Math.round(performance.now()-start);
  await context.setOffline(false);
  await page.reload();
  await page.locator("#language").selectOption("en");
  await restoreProbeDraft(page);
  await download(edited);
  await page.locator("#undo:enabled").press("Enter");
  await page.locator("#redo:enabled").waitFor();
  await download(original);
  await readPinnedStandaloneIfcSite(directory,pin);
  console.log(JSON.stringify({pin,offlineMs,editUndoRedo:true,draftRestored:true,sourceExact:true,editedSha256:createHash("sha256").update(edited).digest("hex")}));
}finally{await browser.close();await closeStaticSite(server);}
