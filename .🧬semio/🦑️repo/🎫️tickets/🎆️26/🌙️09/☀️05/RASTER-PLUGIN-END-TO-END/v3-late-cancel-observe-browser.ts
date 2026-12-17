import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  await page.mouse.click(bucketPoint.x, bucketPoint.y);\n  const filled =';
assert.equal(source.split(anchor).length,2);
source=source.replace(anchor,`
  await seatLocale(page,"de");
  const germanEditor=surface.getByRole("application").first();
  await germanEditor.focus();await page.keyboard.press("w");
  await surface.and(page.locator('[data-scene-utility="selectWand"]')).waitFor({timeout:15000});
  await page.getByRole("button",{name:"Aufgaben",exact:true}).click();
  await germanEditor.focus();await page.keyboard.press("Enter");
  await surface.getByRole("status").filter({hasText:/^Passende Pixel werden gesucht;/}).waitFor({timeout:15000});
  const cancel=page.getByRole("button",{name:/ abbrechen$/i}).and(page.locator('[data-semio-task-manager-cancel^="operation:"]:visible'));
  await cancel.waitFor({state:"visible",timeout:15000});
  const taskId=await cancel.getAttribute("data-semio-task-manager-cancel");assert(taskId?.startsWith("operation:"));
  await cancel.click();
  await page.waitForFunction(()=>globalThis.__v3CancelProbe?.reply!==undefined,null,{timeout:120000});
  const observed=await page.evaluate(()=>globalThis.__v3CancelProbe);
  console.log("[V3 LATE CANCEL]",JSON.stringify({taskId,...observed}));
  assert.equal(observed.reply.kind,"false","No published-but-retained false was observed; null and normal success are not proof");
  assert.deepEqual(observed.reply.target,observed.target,"native response must belong to original Tasks binding");
  await cancel.waitFor({state:"hidden",timeout:90000});
  await surface.getByRole("status").filter({hasText:/^Passende Pixel werden gesucht;/}).waitFor({state:"hidden",timeout:90000});
  await page.getByRole("button",{name:"Aufgaben",exact:true}).click();
  const prior=await page.evaluate(()=>(globalThis.__v3Admissions??[]).length);
  await germanEditor.focus();await page.keyboard.press("m");await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
  await page.keyboard.press("ArrowRight");await page.keyboard.press("ArrowDown");await page.keyboard.press("Enter");
  await page.waitForFunction(({prior,instanceId,operation})=>(globalThis.__v3Admissions??[]).slice(prior).some(row=>row.instanceId===instanceId&&row.operation!==operation&&row.completed&&!row.fault),{prior,instanceId:observed.instanceId,operation:observed.operation},{timeout:90000});
  console.log("[V3 LATE CANCEL] native false, original task retirement and later real admission passed");
  await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
`+anchor);
const pageAnchor="  const page = await (await browser.newContext(options)).newPage();";assert.equal(source.split(pageAnchor).length,2);
const cancelNeedle="const cancel = () => onAction(typedOperationCancellationActionV1(action, startedOperation), origin, false, undefined, actionOwner);";
const servedCancelNeedle=cancelNeedle.replace("origin, false, undefined, actionOwner","origin, false, void 0, actionOwner");
const cancelReplacement=`const cancel = () => {
  const request = typedOperationCancellationActionV1(action, startedOperation);
  globalThis.__v3CancelProbe = { instanceId: targetSession.instanceId, operation: startedOperation.operationId, generation: startedOperation.generation, target: { operationId: request.args.operationId, generation: request.args.generation } };
  return onAction(request, origin, false, undefined, actionOwner);
};`;
const traceNeedle="let response;";
const traceStart=traceNeedle+"\nconst traceArgs = action.args ?? {}; const traceWindow = String(traceArgs.windowId ?? dispatchWindowId ?? \"\"); const traceRelevant = (action.action === \"hostEvent\" && traceWindow.includes(\"raster-composite\")) || (action.action === \"cancelTypedOperation\" && traceArgs.operationId === globalThis.__v3CancelProbe?.target.operationId && traceArgs.generation === globalThis.__v3CancelProbe?.target.generation && targetSession.instanceId === globalThis.__v3CancelProbe?.instanceId); const tracePush = (phase, value) => { if (!traceRelevant) return; const rows = (globalThis.__v3CancelChronology ??= []); if (rows.length < 128) rows.push({phase, at: performance.now(), inputSeq: entry.provenance.inputSeq, action: action.action, instanceId: targetSession.instanceId, windowId: traceWindow, kind: traceArgs.kind, operationId: traceArgs.operationId, generation: traceArgs.generation, value}); }; tracePush(\"begin\", null);";
const traceCatchNeedle="} catch (invokeError) {";
const traceCatch=traceCatchNeedle+' tracePush("error", String(invokeError));';
const traceResponse='tracePush("reply", response.output === false ? "false" : response.output === null ? "null" : response.output === undefined ? "undefined" : "other");';
const admissionNeedle="const startedOperation = startedTypedOperationV1(response.output);";
const admissionReplacement=admissionNeedle+`\nif (action.action === "cancelTypedOperation" && globalThis.__v3CancelProbe) {
  const target = {operationId: action.args?.operationId, generation: action.args?.generation};
  if (targetSession.instanceId === globalThis.__v3CancelProbe.instanceId && target.operationId === globalThis.__v3CancelProbe.target.operationId && target.generation === globalThis.__v3CancelProbe.target.generation) {
    globalThis.__v3CancelProbe.reply = {target, kind: response.output === false ? "false" : response.output === null ? "null" : response.output === undefined ? "undefined" : "other", value: response.output};
  }
}
if (startedOperation !== undefined) {
  const row = {instanceId: targetSession.instanceId, operation: startedOperation.operationId, completed: false, fault: false};
  (globalThis.__v3Admissions ??= []).push(row);
  const stop = plugin.subscribeOperationCompletions(targetSession.instanceId, result => { if (result.instanceId === targetSession.instanceId && result.operation === startedOperation.operation) { row.completed = true; row.fault = result.fault !== undefined; stop(); } });
}`;
const live="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(await readFile(live,"utf8"));
assert.equal(compiled.split(cancelNeedle).length,2);assert.equal(compiled.split(admissionNeedle).length,2);
assert.equal(compiled.split(traceNeedle).length,2);assert.equal(compiled.split(traceCatchNeedle).length,2);
new Bun.Transpiler({loader:"js"}).transformSync(compiled.replace(traceNeedle,traceStart).replace(traceCatchNeedle,traceCatch).replace(cancelNeedle,cancelReplacement).replace(admissionNeedle,traceResponse+"\n"+admissionReplacement));
const setup=`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"),async route=>{
    try {
      const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
      const response=await route.fetch({headers});assert.equal(response.status(),200);let code=await response.text();
      const cancel=${JSON.stringify(servedCancelNeedle)},cancelBody=${JSON.stringify(cancelReplacement)},admission=${JSON.stringify(admissionNeedle)},admissionBody=${JSON.stringify(admissionReplacement)};
      assert.equal(code.split(cancel).length,2,"served cancel anchor changed");assert.equal(code.split(admission).length,2,"served response anchor changed");
      const traceNeedle=${JSON.stringify(traceNeedle)},traceStart=atob(${JSON.stringify(Buffer.from(traceStart).toString("base64"))}),traceCatchNeedle=${JSON.stringify(traceCatchNeedle)},traceCatch=${JSON.stringify(traceCatch)},traceResponse=${JSON.stringify(traceResponse)};\n      assert.equal(code.split(traceNeedle).length,2,"served trace start changed");assert.equal(code.split(traceCatchNeedle).length,2,"served trace catch changed");\n      code=code.replace(traceNeedle,traceStart).replace(traceCatchNeedle,traceCatch).replace(cancel,cancelBody).replace(admission,traceResponse+"\\n"+admissionBody);await route.fulfill({response,body:code});
    } catch(error) { await route.abort();throw error; }
  });
`;
source=source.replace(pageAnchor,pageAnchor+"\n"+setup);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[V3 LATE CANCEL] source anchors and syntax verified; browser not launched");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass V3 server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="128";
await plugin({name:"v3-late-cancel",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
