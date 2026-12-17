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
    const editor=surface.getByRole("application",{name:"Image editor"});
    await editor.focus();await page.keyboard.press("b");
    await surface.and(page.locator('[data-scene-utility="paintBrush"]')).waitFor({timeout:30000});
    const toolPanel = page.getByRole("button", {name:"Tool",exact:true}).filter({visible:true}).first();
    if (await toolPanel.getAttribute("aria-pressed") !== "true") await toolPanel.click();
    const slider = page.getByRole("slider", {name:"Size",exact:true}).filter({visible:true}).first();
    const maximum = await slider.getAttribute("aria-valuemax");
    assert(maximum && Number(maximum) >= 256, "The Brush maximum must span the imported source");
    await slider.press("End");
    await slider.and(page.locator('[aria-valuenow="'+maximum+'"]')).waitFor({timeout:30000});
    await toolPanel.click();
    await page.exposeBinding("__escapeOnBrushAdmission", async () => { await page.keyboard.press("Escape"); });
    await page.evaluate(()=>{(globalThis as any).__brushEscapeTrace=[];(globalThis as any).__brushEscapeArmed=true});
    await editor.focus();await page.keyboard.press("Enter");
    try {
      await page.waitForFunction(()=>(globalThis as any).__brushEscapeTrace?.some((x:any)=>x.kind==="editorAdmitted"),undefined,{timeout:25000});
    } catch (error) {
      console.log("[BRUSH ESCAPE] admission trace", JSON.stringify(await page.evaluate(()=>(globalThis as any).__brushEscapeTrace)));
      throw error;
    }
    let trace=await page.evaluate(()=>(globalThis as any).__brushEscapeTrace);
    console.log("[BRUSH ESCAPE] before Escape", JSON.stringify(trace));
    if(trace.some((x:any)=>x.kind==="terminal"))throw Error("INCONCLUSIVE: native operation completed before Escape");
    try {
      await page.waitForFunction(()=>(globalThis as any).__brushEscapeTrace?.some((x:any)=>x.kind==="cancel"),undefined,{timeout:15000});
    } catch (error) {
      console.log("[BRUSH ESCAPE] cancellation trace", JSON.stringify(await page.evaluate(()=>(globalThis as any).__brushEscapeTrace)));
      throw error;
    }
    await page.waitForFunction(()=>(globalThis as any).__brushEscapeTrace?.some((x:any)=>x.kind==="terminal"),undefined,{timeout:45000});
    await page.waitForFunction(()=>(globalThis as any).__brushEscapeTrace?.some((x:any)=>x.kind==="cancelResult"),undefined,{timeout:30000});
    trace=await page.evaluate(()=>(globalThis as any).__brushEscapeTrace);
    const admitted=trace.find((x:any)=>x.kind==="editorAdmitted"),cancel=trace.find((x:any)=>x.kind==="cancel"),terminal=trace.find((x:any)=>x.kind==="terminal");
    assert.deepEqual([cancel.instance,cancel.operation,cancel.generation],[admitted.instance,admitted.operation,admitted.generation]);
    assert.deepEqual([terminal.instance,terminal.operation,terminal.generation],[admitted.instance,admitted.operation,admitted.generation]);
    if(trace.indexOf(terminal)<trace.indexOf(cancel))throw Error("INCONCLUSIVE: terminal preceded native cancellation request");
    console.log("[BRUSH ESCAPE] actual correlated lifecycle",JSON.stringify(trace));
    if(terminal.unconfirmed)throw Error("INCONCLUSIVE: shell completion watchdog expired");
    const cancellation=trace.find((x:any)=>x.kind==="cancelResult");
    assert.deepEqual([cancellation.instance,cancellation.operation,cancellation.generation],[admitted.instance,admitted.operation,admitted.generation]);
    assert.equal(cancellation.outcome,"applied","Original typed cancellation must be accepted");
    await page.evaluate(()=>{(globalThis as any).__brushEscapeArmed=false;});
    const after = await png(page);
    assert(after.data.equals(before.data),"Cancel must preserve the complete exported image");
    assert.equal(await importedAsset(page),originalAsset,"Cancel must preserve the original layer asset");
    const selectedLayer=await artifactLayer(page,"Imported Image");
    await selectedLayer.row.getByRole("button",{name:"Imported Image",exact:true}).click();
    await selectedLayer.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});
    await selectedLayer.panel.click();
    await editor.focus();await editor.press("e");
    await surface.and(page.locator('[data-scene-utility="paintEraser"]')).waitFor({timeout:30000});
    await editor.press("Enter");
    const erasedAsset=await waitForImportedAsset(page,originalAsset,true);
    assert(Number(maximum)/2>Math.hypot(source.info.width/2,source.info.height/2),"The hard Eraser radius must cover the entire imported layer");
    const expected=Buffer.alloc(before.data.length);
    assert((await png(page)).data.equals(expected),"The next maximum-size Eraser must clear the full 256-pixel-wide source");
    await action(page,"undo");await waitForImportedAsset(page,originalAsset);
    assert((await png(page)).data.equals(before.data),"Undo must restore the exact initial image");
    await action(page,"redo");await waitForImportedAsset(page,erasedAsset);
    assert((await png(page)).data.equals(expected),"Redo must reproduce the exact full-layer erase");
    console.log("[BRUSH ESCAPE] native acceptance, exact preserved image, next stroke, Undo and Redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {`);
const routeAnchor='  if (process.env.RASTER_CHECK_WHEEL_ZOOM === "1") {\n    await page.route((url)';
assert.equal(source.split(routeAnchor).length,2,"Program dispatch route changed");
source=source.replace(routeAnchor,String.raw`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🧭️input-funnel/🟦️.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const direct=body.match(/^\s*const directOutcome = await dispatchDirectBrowserActorAction\([^\n]+;$/m)?.[0];
    assert(direct,"Input funnel direct dispatch anchor changed");
    body=body.replace(direct,()=>direct+" if(globalThis.__brushEscapeArmed) globalThis.__brushEscapeTrace.push({kind:'directOutcome',action:action2.action,actor:actor!==null,outcome:directOutcome?.kind??null});");
    await route.fulfill({response,body});
  });
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🖌️Paint2dHost/✍️editing/🟦️.tsx"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const pairs=[
      ["const dispatchEdit = async (action, payload, preAdmissionSignal, preview) => {", "const dispatchEdit = async (action, payload, preAdmissionSignal, preview) => { if(globalThis.__brushEscapeArmed) globalThis.__brushEscapeTrace.push({kind:'editorDispatch',action});"],
      ["const cancelRequested = submission.current?.cancelRequested === true;", "const cancelRequested = submission.current?.cancelRequested === true; if(action==='paintStroke' && globalThis.__brushEscapeArmed) { globalThis.__brushEscapeTrace.push({kind:'editorAdmitted',instance:String(operation.instanceId),operation:String(operation.operationId),generation:String(operation.generation)}); queueMicrotask(()=>{ void globalThis.__escapeOnBrushAdmission(); }); }"]
    ];
    for(const [needle,replacement] of pairs){assert.equal(body.split(needle).length,2,"Editor instrumentation anchor changed: "+needle);body=body.replace(needle,replacement);}
    await route.fulfill({response,body});
  });
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🚀️program-dispatch/🟦️.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const patches=[
      ["const startedOperation = startedTypedOperationV1(response.output);", "const startedOperation = startedTypedOperationV1(response.output); if(globalThis.__brushEscapeArmed) globalThis.__brushEscapeTrace.push({kind:'programResponse',action:action.action,admitted:!!startedOperation,keys:typeof response.output==='object'&&response.output?Object.keys(response.output):[]}); if(action.action===\"paintStroke\" && globalThis.__brushEscapeArmed && startedOperation) (globalThis.__brushEscapeTrace??=[]).push({kind:\"admitted\",instance:String(targetSession.instanceId),operation:String(startedOperation.operationId),generation:String(startedOperation.generation)});"],
      ["const cancel = () => onAction(typedOperationCancellationActionV1(action, startedOperation), origin, false, void 0, actionOwner);", "const cancel = () => { if(action.action===\"paintStroke\" && globalThis.__brushEscapeArmed) (globalThis.__brushEscapeTrace??=[]).push({kind:\"cancel\",instance:String(targetSession.instanceId),operation:String(startedOperation.operationId),generation:String(startedOperation.generation)}); const result = onAction(typedOperationCancellationActionV1(action, startedOperation), origin, false, void 0, actionOwner); if(action.action==='paintStroke' && globalThis.__brushEscapeArmed) void Promise.resolve(result).then(value=>{ (globalThis.__brushEscapeTrace??=[]).push({kind:'cancelResult',instance:String(targetSession.instanceId),operation:String(startedOperation.operationId),generation:String(startedOperation.generation),outcome:value?.kind??null}); }); return result; };"],
      ["const completion = await awaitOperationSettle(plugin, targetSession.instanceId, startedOperation?.operation);", "const completion = await awaitOperationSettle(plugin, targetSession.instanceId, startedOperation?.operation); if(action.action===\"paintStroke\" && globalThis.__brushEscapeArmed && startedOperation) (globalThis.__brushEscapeTrace??=[]).push({kind:\"terminal\",instance:String(targetSession.instanceId),operation:String(startedOperation.operationId),generation:String(startedOperation.generation),unconfirmed:completion===null,fault:completion?.fault?.fault?.code??null,revision:String(completion?.revision??''),output:JSON.stringify(completion?.terminalOutput??null,(_key,value)=>typeof value==='bigint'?String(value):value).slice(0,512)});"]
    ];
    for(const [needle,replacement] of patches){assert.equal(body.split(needle).length,2,"Dispatch instrumentation anchor changed: "+needle);body=body.replace(needle,replacement)}
    await route.fulfill({response,body});
  });
`+routeAnchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[BRUSH ESCAPE] workflow anchors and syntax verified; transformed dispatch anchors require runtime verification");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the managed React address");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="256";
process.env.RASTER_WORKFLOW_DIAGNOSTIC_COMPRESSED="1";
await plugin({name:"brush-escape-probe",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
