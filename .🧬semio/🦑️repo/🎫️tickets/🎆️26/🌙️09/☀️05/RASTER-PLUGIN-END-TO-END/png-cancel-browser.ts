import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir,target=join(root,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  await imported.panel.click();\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {';
assert.equal(source.split(anchor).length,2,"Imported layer hook changed");
source=source.replace(anchor,`  await imported.panel.click();
  {
    const inspection=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();
    await inspection.click();
    const layerCount=()=>surface.evaluate(element=>JSON.parse(element.getAttribute("data-layers-json")??"[]").length);
    for(let i=0;i<Number(process.env.RASTER_EXPORT_CANCEL_DUPLICATES??1);i++){
      const count=await layerCount();
      await page.getByRole("button",{name:"Duplicate Layer",exact:true}).filter({visible:true}).first().press("Enter");
      await page.waitForFunction(({selector,count})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").length===count+1,{selector:composite,count},{timeout:30000});
    }
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    assert.deepEqual((await png(page)).data,before.data,"Duplicate edit must preserve initial pixels");
    const savedLayers=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
    const savedAssets=JSON.parse((await surface.getAttribute("data-assets-json"))??"{}");
    const downloads:string[]=[];const onDownload=(download:any)=>downloads.push(download.suggestedFilename());page.on("download",onDownload);
    const tasks=page.getByRole("button",{name:/^(Tasks|Tasks [0-9]+)$/i}).filter({visible:true}).first();
    await tasks.click();
    await page.evaluate(() => { const records:any[]=[]; (globalThis as any).__pngCancelTaskRecords=records; const scan=()=>{const rows=[...document.querySelectorAll("[data-semio-task-manager-task]")].map(e=>({id:e.getAttribute("data-semio-task-manager-task"),state:e.getAttribute("data-semio-task-manager-state"),text:e.textContent?.trim(),buttons:[...e.querySelectorAll("button")].map(b=>({label:b.getAttribute("aria-label"),id:b.getAttribute("data-semio-task-manager-cancel"),disabled:b.disabled}))}));const entry=JSON.stringify(rows);if(records.at(-1)?.rows!==entry)records.push({time:performance.now(),rows:entry})};scan();new MutationObserver(scan).observe(document.body,{subtree:true,childList:true,attributes:true,characterData:true}); });
    const started=performance.now();
    await action(page,"exportPng");
    const cancel=page.getByRole("button",{name:/^(Cancel|Stop) .*Export PNG/i}).filter({visible:true}).first();
    const taskSection=page.locator("section[data-semio-task-manager-tasks]:visible").first();
    if (!(await taskSection.isVisible())) await tasks.click();
    try { await cancel.waitFor({state:"visible",timeout:15000}); } catch(error) {
      console.error("[PNG CANCEL] no active cancel before deadline",{downloads,tasks:await page.locator("[data-semio-task-manager-task]").allTextContents(),observed:await page.evaluate(()=>(globalThis as any).__pngCancelTaskRecords),operations:await page.evaluate(()=>(globalThis as any).__pngOperationTrace??[])});
      if(downloads.length) throw Error("INCONCLUSIVE: export downloaded before an active cancel was observed");
      throw error;
    }
    if(downloads.length) throw Error("INCONCLUSIVE: export downloaded before cancellation");
    const taskId=await cancel.getAttribute("data-semio-task-manager-cancel");assert(taskId,"Export must expose an exact task identity");
    console.log("[PNG CANCEL] active task",taskId);
    await cancel.click();
    const task=page.locator('[data-semio-task-manager-task="'+taskId+'"]');
    console.log("[PNG CANCEL] post-click",{id:taskId,state:await task.getAttribute("data-semio-task-manager-state").catch(()=>null)});
    await page.locator('[data-semio-task-manager-cancel="'+taskId+'"]').waitFor({state:"detached",timeout:90000});
    await page.waitForTimeout(2000);
    assert.deepEqual(downloads,[],"Cancelled PNG operation must not initiate a download");
    assert.deepEqual(JSON.parse((await surface.getAttribute("data-layers-json"))??"[]"),savedLayers,"Cancelled export must preserve layers");
    assert.deepEqual(JSON.parse((await surface.getAttribute("data-assets-json"))??"{}"),savedAssets,"Cancelled export must preserve assets");
    page.off("download",onDownload);
    assert.deepEqual((await png(page)).data,before.data,"Fresh export after cancellation must preserve every pixel");
    await action(page,"undo");
    await page.waitForFunction(({selector,count})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").length===count-1,{selector:composite,count:savedLayers.length},{timeout:30000});
    assert.deepEqual((await png(page)).data,before.data,"Undo must reverse the pre-existing duplicate edit");
    assert.deepEqual(errors,[]);
    console.log("[STAGE] PNG task cancellation, no download, exact recovery and history passed",{taskId,elapsedMs:Math.round(performance.now()-started)});
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {`);
const routeAnchor="  if (process.env.RASTER_CHECK_WHEEL_ZOOM === \"1\") {\n    await page.route((url)";
assert.equal(source.split(routeAnchor).length,2,"PNG program dispatch route changed");
source=source.replace(routeAnchor,`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🚀️program-dispatch/🟦️.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const needle="const startedOperation = startedTypedOperationV1(response.output);";
    assert.equal(body.split(needle).length,2,"PNG dispatch trace anchor changed");body=body.replace(needle,needle+' (globalThis.__pngOperationTrace??=[]).push({action:action.action,address:action.commandAddress,operationId:startedOperation?.operationId??null,generation:startedOperation?.generation??null,origin:actionOrigin!==null,owner:isCurrentEffectOwner(actionOwner),taskManager:lifecycle?.taskManager??null,time:performance.now()});');
    await route.fulfill({response,body});
  });
`+routeAnchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[PNG CANCEL] anchors and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the managed React address");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="256";
await plugin({name:"png-cancel-probe",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
