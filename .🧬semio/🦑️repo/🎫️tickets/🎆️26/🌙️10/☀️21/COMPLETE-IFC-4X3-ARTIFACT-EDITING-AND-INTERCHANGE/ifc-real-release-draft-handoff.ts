/** 🔬 Verifies a real native material draft across two pinned offline releases. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {chromium,type Page} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import {millimetrePsets,millimetreDepth,metreDepth} from "./ifc-r335-fixture.ts";
import wallCases from "./ifc2x3-wall-depth-cases.json";

const [oldPath,oldPin,nextPath,nextPin]=process.argv.slice(2);
const [old,next]=await Promise.all([readPinnedStandaloneIfcSite(oldPath,oldPin),readPinnedStandaloneIfcSite(nextPath,nextPin)]);
const oldDepth=process.env.IFC_HANDOFF_OLD_DEPTH==="1";
const metreFixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");
const materialFixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏠️house/🏠️house.ifc");
const fixture=oldDepth?metreFixture:materialFixture;
const original=await readFile(fixture,"utf8");
const changed=oldDepth?original.replace(metreDepth,metreDepth.replace("3.","4.")):original.replace("(#537),#56);","(#537),#32);");
assert.notEqual(changed,original);
let served=old,cut=false;
const host=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
  if(cut)return new Response(null,{status:503});
  const name=new URL(request.url).pathname.slice(1)||"index.html",bytes=served.get(name);
  if(!bytes)return new Response(null,{status:404});
  return new Response(bytes,{headers:{"cache-control":"no-store","content-type":name.endsWith(".js")?"text/javascript":name.endsWith(".html")?"text/html":"application/octet-stream"}});
}});
const fingerprint=(assets:Map<string,Buffer>)=>{
  const entry=assets.get("index.html")!.toString();
  const loader=entry.match(/loader[.]js\?v=([a-f0-9]+)/u)?.[1];
  const worker=entry.match(/data-ifc-worker-version="([a-f0-9]+)"/u)?.[1];
  assert.ok(loader&&worker,"missing executable release identity");
  return {loader:"./loader.js?v="+loader,worker};
};
const mounted=(page:Page)=>page.evaluate(()=>({
  loader:document.querySelector('script[src*="loader.js?v="]')?.getAttribute("src"),
  worker:document.documentElement.dataset.ifcWorkerVersion,
}));
const download=async(page:Page)=>{
  const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  return readFile(await asset.path(),"utf8");
};

async function verifyDepthOffline(page:Page){
  const millimetres=process.env.IFC_HANDOFF_DEPTH_UNITS==="1";
  const label=millimetres?"psets-mm.ifc":"psets.ifc";
  const imported=millimetres?millimetrePsets():await readFile(metreFixture,"utf8");
  const token=millimetres?millimetreDepth:metreDepth;
  const depth=millimetres?"4000.":"4.";
  const edited=imported.replace(token,token.replace(millimetres?"3000.":"3.",depth));
  assert.notEqual(edited,imported);
  await page.locator("#file").setInputFiles({name:label,mimeType:"application/x-ifc",buffer:Buffer.from(imported)});
  await page.locator('#entity option[value="512"]').waitFor({state:"attached"});
  await page.locator("#entity").selectOption("512");
  assert.equal(await page.locator('label[for="ifc-column-depth"]').textContent(),"Extrusion depth ("+(millimetres?"mm":"m")+")");
  const originalRaster=await page.locator("#view").screenshot();
  await page.locator("#ifc-column-depth").fill(depth);
  await page.locator("#ifc-column-depth-apply").click();
  await page.locator("#undo:enabled").waitFor();
  assert.equal(await download(page),edited);
  assert.notDeepEqual(await page.locator("#view").screenshot(),originalRaster);
  await page.locator("#draft-save").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  assert.equal((await page.reload())?.status(),200);
  assert.deepEqual(await mounted(page),fingerprint(next));
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#draft-resume").click();
  const options=page.locator("#draft-documents option").filter({hasText:label});
  await options.first().waitFor({state:"attached"});
  assert.equal(await options.count(),1);
  await page.locator("#draft-documents").selectOption(await options.first().getAttribute("value")??"");
  await page.locator("#draft-revisions option").first().waitFor({state:"attached"});
  await page.locator("#draft-revisions").selectOption({index:0});
  await page.locator("#draft-open").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.startsWith("Local draft restored"));
  assert.equal(await download(page),edited);
  const restoredRaster=await page.locator("#view").screenshot();
  await page.locator("#undo").click();
  await page.locator("#redo:enabled").waitFor();
  assert.equal(await download(page),imported);
  assert.notDeepEqual(await page.locator("#view").screenshot(),restoredRaster);
  await page.locator("#redo").click();
  await page.locator("#redo:disabled").waitFor();
  assert.equal(await download(page),edited);
  assert.deepEqual(await page.locator("#view").screenshot(),restoredRaster);
}


async function verifyWallOffline(page:Page){
  const wall=await readFile(resolve(wallCases.fixture),"utf8");
  const original="#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);";
  const edited=wall.replace(original,original.replace("450.","600.5"));
  assert.notEqual(edited,wall);
  await page.locator("#file").setInputFiles({name:"wellness-wall.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(wall)});
  await page.locator("#entity-search:enabled").fill("#270549");
  await page.locator('#entity option[value="270549"]').waitFor({state:"attached"});
  await page.locator("#entity").selectOption("270549");
  const body=page.locator("#selected-preview");
  if(await body.isVisible())await body.click();
  await page.getByRole("button",{name:"Read depth"}).click();
  await page.getByLabel("Extrusion depth (mm)").fill("600.5");
  await page.locator("#ifc-column-depth-apply").click();
  await page.locator("#undo:enabled").waitFor();
  assert.equal(await download(page),edited);
  await page.locator("#draft-save").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
  assert.equal((await page.reload())?.status(),200);
  assert.deepEqual(await mounted(page),fingerprint(next));
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#draft-resume").click();
  const options=page.locator("#draft-documents option").filter({hasText:"wellness-wall.ifc"});
  await options.first().waitFor({state:"attached"});
  assert.equal(await options.count(),1);
  await page.locator("#draft-documents").selectOption(await options.first().getAttribute("value")??"");
  await page.locator("#draft-revisions option").first().waitFor({state:"attached"});
  await page.locator("#draft-revisions").selectOption({index:0});
  await page.locator("#draft-open").click();
  await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent?.startsWith("Local draft restored"));
  assert.equal(await download(page),edited);
  await page.locator("#undo").click();
  await page.locator("#redo:enabled").waitFor();
  assert.equal(await download(page),wall);
  await page.locator("#redo").click();
  await page.locator("#redo:disabled").waitFor();
  assert.equal(await download(page),edited);
}

const browser=await chromium.launch();
try{
  const context=await browser.newContext({acceptDownloads:true});
  const retained=await context.newPage();
  await retained.goto(host.url.href);
  await retained.locator("#language").selectOption("en");
  await retained.locator("#editor").waitFor({state:"visible"});
  await retained.waitForFunction(()=>!!navigator.serviceWorker.controller);
  assert.deepEqual(await mounted(retained),fingerprint(old));
  served=next;
  await retained.evaluate(async()=>await (await navigator.serviceWorker.getRegistration())?.update());
  await retained.waitForFunction(async()=>(await navigator.serviceWorker.getRegistration())?.waiting?.state==="installed");
  const editor=await context.newPage();
  editor.setDefaultTimeout(7500);
  await editor.goto(host.url.href);
  assert.deepEqual(await mounted(editor),fingerprint(old));
  await editor.locator("#offline-update-status").waitFor({state:"visible"});
  await editor.locator("#editor").waitFor({state:"visible"});
  await editor.locator("#file").setInputFiles(fixture);
  if(oldDepth){
    await editor.locator('#entity option[value="512"]').waitFor({state:"attached"});
    await editor.locator("#entity").selectOption("512");
    await editor.locator("#ifc-column-depth").fill("4.");
    await editor.locator("#ifc-column-depth-apply").click();
  }else{
    await editor.locator("#entity-search:enabled").fill("537");
    await editor.locator('#entity option[value="537"]').waitFor({state:"attached"});
    await editor.locator("#entity").selectOption("537");
    await editor.locator("#inspect-materials").click();
    await editor.locator('#material-rows button[data-material-id="56"]').waitFor();
    await editor.locator("#material-create-title").click();
    await editor.locator("#material-create-existing").selectOption("32");
    await editor.locator("#material-create-apply").click();
  }
  await editor.locator("#undo:enabled").waitFor();
  assert.equal(await download(editor),changed);
  await editor.locator("#draft-save").click();
  await editor.waitForFunction(()=>document.getElementById("draft-status")?.textContent==="Local draft saved");
  cut=true;
  assert.equal((await editor.reload())?.status(),200);
  assert.deepEqual(await mounted(editor),fingerprint(old));
  await editor.locator("#editor").waitFor({state:"visible"});
  await restoreProbeDraft(editor);
  assert.equal(await download(editor),changed);
  cut=false;
  await editor.close();
  await retained.close();
  const updated=await context.newPage();
  await updated.goto(host.url.href);
  await updated.locator("#editor").waitFor({state:"visible"});
  assert.notDeepEqual(fingerprint(old),fingerprint(next));
  assert.deepEqual(await mounted(updated),fingerprint(next));
  await updated.waitForFunction(async()=>!!navigator.serviceWorker.controller&&(await caches.keys()).filter(key=>key.startsWith("ifc-editor-shell:")).length===1);
  cut=true;
  assert.equal((await updated.reload())?.status(),200);
  await updated.locator("#editor").waitFor({state:"visible"});
  assert.deepEqual(await mounted(updated),fingerprint(next));
  await restoreProbeDraft(updated);
  assert.equal(await download(updated),changed);
  await updated.locator("#undo").click();
  await updated.locator("#redo:enabled").waitFor();
  assert.equal(await download(updated),original);
  const depthVerified=process.env.IFC_HANDOFF_DEPTH==="1";
  if(depthVerified){
    const depth=await context.newPage();
    depth.setDefaultTimeout(7500);
    assert.equal((await depth.goto(host.url.href))?.status(),200);
    assert.deepEqual(await mounted(depth),fingerprint(next));
    await depth.locator("#editor").waitFor({state:"visible"});
    await verifyDepthOffline(depth);
  }
  const wallVerified=process.env.IFC_HANDOFF_WALL==="1";
  if(wallVerified){
    const wall=await context.newPage();
    wall.setDefaultTimeout(7500);
    assert.equal((await wall.goto(host.url.href))?.status(),200);
    assert.deepEqual(await mounted(wall),fingerprint(next));
    await wall.locator("#editor").waitFor({state:"visible"});
    await verifyWallOffline(wall);
  }
  console.log(JSON.stringify({oldPin,nextPin,oldControlledOnline:true,oldRestoredOffline:true,newRestoredOffline:true,undoExact:true,oldDepth,depthVerified,wallVerified}));
}finally{await browser.close();host.stop(true);}
