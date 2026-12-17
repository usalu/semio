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
  await page.waitForFunction(()=>globalThis.__lateCancelProbe?.done===true,null,{timeout:120000});
  const probe=await page.evaluate(()=>globalThis.__lateCancelProbe);
  console.log("[LATE CANCEL]",JSON.stringify(probe));
  assert.equal(probe.completionObserved,true);assert.equal(probe.cancelSent,true);
  assert(probe.operation&&probe.generation&&probe.instanceId!==undefined);
  await cancel.waitFor({state:"hidden",timeout:30000});
  await surface.getByRole("status").filter({hasText:/^Passende Pixel werden gesucht;/}).waitFor({state:"hidden",timeout:30000});
  await page.getByRole("button",{name:"Aufgaben",exact:true}).click();
  await germanEditor.focus();await page.keyboard.press("m");
  await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
  const priorAdmissions=await page.evaluate(()=>(globalThis.__lateCancelAdmissions??[]).length);
  await page.keyboard.press("ArrowRight");await page.keyboard.press("ArrowDown");await page.keyboard.press("Enter");
  await page.waitForFunction(({instanceId,operation,priorAdmissions})=>(globalThis.__lateCancelAdmissions??[]).slice(priorAdmissions).some(row=>row.instanceId===instanceId&&row.operation!==operation&&row.completed===true),{instanceId:probe.instanceId,operation:probe.operation,priorAdmissions},{timeout:90000});
  const later=await page.evaluate(({instanceId,operation,priorAdmissions})=>(globalThis.__lateCancelAdmissions??[]).slice(priorAdmissions).find(row=>row.instanceId===instanceId&&row.operation!==operation&&row.completed===true),{instanceId:probe.instanceId,operation:probe.operation,priorAdmissions});
  assert(later&&!later.fault,"later selection must complete without a native fault");
  console.log("[LATE CANCEL] real terminal, late original cancel and later selection completed",taskId);
  await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
`+anchor);
const pageAnchor="  const page = await (await browser.newContext(options)).newPage();";
assert.equal(source.split(pageAnchor).length,2);
const needle="const cancel = () => onAction(typedOperationCancellationActionV1(action, startedOperation), origin, false, undefined, actionOwner);";
const servedNeedle=needle.replace("origin, false, undefined, actionOwner","origin, false, void 0, actionOwner");
const admissionNeedle="const startedOperation = startedTypedOperationV1(response.output);";
const admissionInjection=admissionNeedle+"\nif (startedOperation !== undefined) { const row = {instanceId: targetSession.instanceId, operation: startedOperation.operationId, completed: false, fault: false}; (globalThis.__lateCancelAdmissions ??= []).push(row); const stop = plugin.subscribeOperationCompletions(targetSession.instanceId, result => { if (result.instanceId === targetSession.instanceId && result.operation === startedOperation.operation) { row.completed = true; row.fault = result.fault !== undefined; stop(); } }); }";
const injected=`const cancel = () => new Promise((resolve, reject) => {
  const probe = globalThis.__lateCancelProbe = { operation: startedOperation.operationId, generation: startedOperation.generation, instanceId: targetSession.instanceId, completionObserved: false, cancelSent: false, done: false };
  let unsubscribe = () => {};
  let settled = false;
  const timer = setTimeout(() => { if (settled) return; settled = true; unsubscribe(); probe.error = "completion-timeout"; probe.done = true; reject(new Error("late-cancel-probe.completion-timeout")); }, 90000);
  unsubscribe = plugin.subscribeOperationCompletions(targetSession.instanceId, result => {
    if (settled || result.instanceId !== targetSession.instanceId || result.operation !== startedOperation.operation) return;
    settled = true; clearTimeout(timer); unsubscribe(); probe.completionObserved = true;
    probe.cancelSent = true;
    Promise.resolve(onAction(typedOperationCancellationActionV1(action, startedOperation), origin, false, undefined, actionOwner)).then(result => { probe.outcome = result; probe.done = true; resolve(result); }, error => { probe.error = String(error); probe.done = true; reject(error); });
  });
});`;
const live="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts";
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(await readFile(live,"utf8"));
assert.equal(compiled.split(needle).length,2,"live transformed cancellation binding changed");
assert.equal(compiled.split(admissionNeedle).length,2,"live transformed admission binding changed");
new Bun.Transpiler({loader:"js"}).transformSync(compiled.replace(needle,injected).replace(admissionNeedle,admissionInjection));
const setup=`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});assert.equal(response.status(),200);
    try {
      let code=await response.text();const needle=${JSON.stringify(servedNeedle)},replacement=${JSON.stringify(injected)},admission=${JSON.stringify(admissionNeedle)},admissionReplacement=${JSON.stringify(admissionInjection)};
      assert.equal(code.split(needle).length,2,"served cancel binding changed");assert.equal(code.split(admission).length,2,"served admission binding changed");
      code=code.replace(needle,replacement).replace(admission,admissionReplacement);
      await route.fulfill({response,body:code});
    } catch (error) { await route.abort(); throw error; }
  });
`;
source=source.replace(pageAnchor,pageAnchor+"\n"+setup);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[LATE CANCEL] exact source anchor, injected syntax, workflow syntax verified; browser not launched");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the 6194 React URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="128";
await plugin({name:"late-cancel",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
