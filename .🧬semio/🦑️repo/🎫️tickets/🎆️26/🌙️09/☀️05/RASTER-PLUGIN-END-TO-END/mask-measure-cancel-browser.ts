import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const root = import.meta.dir, target = join(root, "🔬️raster-browser-workflow.ts");
let source = await readFile(target, "utf8");
const anchor = '  if (process.env.RASTER_CHECK_MASK === "1") {';
assert.equal(source.split(anchor).length, 2);
source = source.replace(anchor, `
  {
    await editor.focus(); await page.keyboard.press("m");
    await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
    for(let i=1;i<7;i++)await page.keyboard.press("Shift+ArrowRight");
    for(let i=1;i<5;i++)await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Enter");
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});
    const inspection=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();
    await inspection.click(); await page.getByRole("button",{name:"Mask From Selection",exact:true}).click();
    const maskState=()=>surface.evaluate(element=>(JSON.parse(element.getAttribute("data-layers-json")??"[]") as any[]).find(layer=>layer.name==="Imported Image")?.mask);
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.imageKey),composite,{timeout:30000});
    const initial=await maskState(); await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    const original=await png(page);
    const target=page.getByRole("combobox",{name:"Edit target",exact:true}).filter({visible:true}).first();
    if(!(await target.isVisible())){const rail=page.getByRole("button",{name:"Tool",exact:true});if(await rail.getAttribute("aria-pressed")!=="true")await rail.click();const bucket=page.getByRole("tab",{name:"Bucket",exact:true});if(await bucket.getAttribute("aria-selected")!=="true")await bucket.click();}
    const bucket=page.getByRole("tab",{name:"Bucket",exact:true});if(await bucket.isVisible()&&await bucket.getAttribute("aria-selected")!=="true")await bucket.click();
    await target.click();await page.getByRole("option",{name:"Mask",exact:true}).click();await target.and(page.locator('[data-published-value="mask"]')).waitFor({timeout:30000});
    const slider=page.getByRole("slider",{name:"Mask value",exact:true});await slider.press("Home");
    const rail=slider.locator('xpath=ancestor::*[@data-slot="slider"][1]');
    await rail.and(page.locator('[data-published-value="0"]')).waitFor({timeout:30000});
    await page.evaluate(()=>{(globalThis as any).__maskCancelArm=true;});await slider.press("ArrowRight");
    await page.waitForFunction(()=>(globalThis as any).__maskCancelHeld===true,null,{timeout:30000});
    for(let i=2;i<=32;i++)await slider.press("ArrowRight");
    await slider.and(page.locator('[aria-valuenow="32"]')).waitFor({timeout:30000});
    const tool=page.getByRole("button",{name:"Tool",exact:true,pressed:true});if(await tool.isVisible())await tool.click();
    await editor.focus();await surface.and(page.locator('[data-scene-utility="paintBucket"]')).waitFor({timeout:15000});
    await page.keyboard.press("Enter");
    await page.waitForFunction(()=>(globalThis as any).__maskCancelTraceReady===true,null,{timeout:15000});
    await surface.getByRole("status").filter({hasText:/^Editing image;/}).waitFor({timeout:15000});
    await page.keyboard.press("Escape");
    await surface.getByRole("status").filter({hasText:/^Editing image;/}).waitFor({state:"hidden",timeout:15000});
    const beforeRelease=await page.evaluate(()=>(globalThis as any).__maskCancelEvents??[]);
    assert(!beforeRelease.some((event:any)=>event.action==="fillRegion"),"The cancelled Bucket must not enter the funnel while measure is held");
    await page.evaluate(()=>{(globalThis as any).__maskCancelRelease();});
    await page.getByRole("button",{name:"Tool",exact:true}).click();
    await rail.and(page.locator('[data-published-value="32"]')).waitFor({timeout:30000});
    await page.getByRole("button",{name:"Tool",exact:true,pressed:true}).click();
    await page.waitForFunction(()=>(globalThis as any).__maskCancelEvents?.some((event:any)=>event.action==="measure-reply"&&event.value===32),null,{timeout:30000});
    const events=await page.evaluate(()=>(globalThis as any).__maskCancelEvents??[]);
    assert(!events.some((event:any)=>event.action==="fillRegion"),"The cancelled Bucket must not enter after release");
    assert.equal((await maskState()).imageKey,initial.imageKey);assert.deepEqual((await png(page)).data,original.data,"Cancellation must preserve full exported RGBA");
    await editor.focus();await page.keyboard.press("Enter");
    await page.waitForFunction(({selector,key})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.imageKey&&layer.mask.imageKey!==key),{selector:composite,key:initial.imageKey},{timeout:30000});
    const updated=await maskState();const edited=(await png(page)).data;
    for(let y=0;y<before.info.height;y++)for(let x=0;x<before.info.width;x++){
      const selected=x>=left+16&&x<left+23&&y>=top+16&&y<top+21, i=(y*before.info.width+x)*4;
      assert.equal(edited[i+3],selected?32:original.data[i+3],"The next Bucket must set exactly the selected mask alpha");
      if(!selected)assert.deepEqual(edited.subarray(i,i+4),original.data.subarray(i,i+4));
    }
    await action(page,"undo");await page.waitForFunction(({selector,key})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.imageKey===key),{selector:composite,key:initial.imageKey},{timeout:30000});assert.deepEqual((await png(page)).data,original.data);
    await action(page,"redo");await page.waitForFunction(({selector,key})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:any)=>layer.name==="Imported Image"&&layer.mask?.imageKey===key),{selector:composite,key:updated.imageKey},{timeout:30000});assert.deepEqual((await png(page)).data,edited);
    console.log("[STAGE] Held measure, cancelled Bucket, next Bucket and exact undo/redo passed",JSON.stringify(events));
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
` + anchor);
const bucketStart=source.indexOf('  await page.mouse.click(bucketPoint.x, bucketPoint.y);\n  const filled =');
const bucketEnd=source.indexOf('  console.log("[STAGE] Bucket PNG pixel oracle, undo, and redo passed", { bucketRegions });',bucketStart);
assert(bucketStart>=0&&bucketEnd>bucketStart);
source=source.slice(0,bucketStart)+source.slice(bucketEnd+'  console.log("[STAGE] Bucket PNG pixel oracle, undo, and redo passed", { bucketRegions });'.length);
const routeAnchor='  if (process.env.RASTER_CHECK_WHEEL_ZOOM === "1") {\n    await page.route((url)';
assert.equal(source.split(routeAnchor).length,2);
source=source.replace(routeAnchor,`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🎚️window-measures/🟦️.tsx"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const needle="return onAction2(action);";if(body.split(needle).length!==2){await route.fulfill({response,body});return;}
    body=body.replace(needle,'const result = onAction2(action); if (descriptor.action !== "setMaskValue") return result; let gate=Promise.resolve(); if (globalThis.__maskCancelArm) { globalThis.__maskCancelArm=false; globalThis.__maskCancelHeld=true; gate=new Promise(resolve=>globalThis.__maskCancelRelease=resolve); } return Promise.resolve(result).then(async reply=>{ await gate; (globalThis.__maskCancelEvents??=[]).push({action:"measure-reply",value,time:performance.now()}); return reply; });');
    await route.fulfill({response,body});
  });
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🖱️shell-actions/🟦️.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();const marker="const requestedWindowId = inputActionWindowV1(requested, activeWindowIdRef.current);";
    if(body.split(marker).length!==2){await route.fulfill({response,body});return;}body=body.replace(marker,marker+' globalThis.__maskCancelTraceReady=true; if(requested.action === "fillRegion") (globalThis.__maskCancelEvents??=[]).push({action:requested.action,time:performance.now()});');await route.fulfill({response,body});
  });
`+routeAnchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[MASK CANCEL] anchors and syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"));
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"mask-cancel-probe",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
