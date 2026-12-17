import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir,target=join(root,"🔬️raster-browser-workflow.ts");
const large=process.env.RASTER_CLIPBOARD_LARGE==="1";
const systemPng=process.env.RASTER_SYSTEM_PNG==="1";
let source=await readFile(target,"utf8");const stage=await readFile(join(root,systemPng?"raster-system-png-browser-stage.ts":large?"raster-clipboard-browser-large-stage.ts":"raster-clipboard-browser-stage.ts"),"utf8");
if(large){
  const colorAnchor = "const color = (process.env.RASTER_RESIZE_ASYMMETRIC";
  assert.equal(source.split(colorAnchor).length,2,"Large clipboard fixture anchor changed");
  source=source.replace(colorAnchor,"const color = diagnostic ? [16+(x>>6)*22,25+(y>>6)*18,55+(x>>6)*12+(y>>6)*11,255] : (process.env.RASTER_RESIZE_ASYMMETRIC");
}
if(process.env.RASTER_SKIP_ACTIVE_ARTIFACT_CLICK === "1") {
  const initial = '    await panel.click();\n  }\n  const canvasWitness';
  assert.equal(source.split(initial).length,2,"Initial Artifact hook changed");
  source=source.replace(initial,'    if (await panel.getAttribute("data-active") !== "true" || !(await row.isVisible())) await panel.click();\n  }\n  const canvasWitness');
}
const beforeBoot='  await recordBrowserDiagnostics(page);\n  await boot(page);';
assert.equal(source.split(beforeBoot).length,2,"Boot anchor changed");
const observe = '  page.on("console", message => { const line = message.text(); if (/raster clipboard (?:producer|close)|retained clone byte progress overflow/.test(line)) console.log("[CLIPBOARD NATIVE]", line.slice(0, 900)); });\n';
source=source.replace(beforeBoot,observe+'  await page.addInitScript(() => { let text=""; Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText:async(value:string)=>{text=value;(globalThis as any).__rasterSterileClipboard=value},readText:async()=>text}}); });\n'+beforeBoot);
if(process.env.RASTER_STAGED_COMPACT_PNG === "1") {
  const carrier = `  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/📥️invocation-frames/🟦️.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const marker="packBytes: bytes.map((byte) => packUInt(BigInt(byte)))";
    assert.equal(body.split(marker).length,2,"Raster compact Pack carrier anchor changed");
    body=body.replace(marker,'packBytes: (fragment.schema === "s.raster.clipboard.v1" || fragment.schema === "semio.clipboard.png.v1") ? Uint8Array.from(bytes) : bytes.map((byte) => packUInt(BigInt(byte)))');
    await route.fulfill({response,body});
  });\n`;
  source=source.replace(beforeBoot,carrier+beforeBoot);
}
if(/:61(?:7[89]|8[01234])\//.test(process.argv[2]??"")){
  const bridgeProbe = `  await page.route(url => decodeURIComponent(url.pathname).endsWith("/🚀️program-dispatch/🟦️.ts"), async route => {
    const headers={...route.request().headers()}; delete headers["if-none-match"]; delete headers["if-modified-since"];
    const response=await route.fetch({headers});
    let body=await response.text();
    const marker="const startedOperation = startedTypedOperationV1(response.output);";
    assert.equal(body.split(marker).length,2,"Clipboard operation probe anchor changed");
    body=body.replace(marker,marker+' if(["copy","cut","paste"].includes(action.action)) console.warn("raster clipboard producer operation "+action.action+" "+String(startedOperation?.operation)+" id="+String(startedOperation?.operationId)+" generation="+String(startedOperation?.generation));');
    const settled = "const completion = await awaitOperationSettle(targetSession.instanceId, startedOperation?.operation);";
    assert.equal(body.split(settled).length,2,"Clipboard terminal probe anchor changed");
    body=body.replace(settled,settled+' if(action.action==="copy" || action.action==="cut" || action.action==="paste") console.warn("raster clipboard producer terminal "+JSON.stringify(completion?.fault??null));');
    await route.fulfill({response,body});
  });\n`;
  source=source.replace(beforeBoot,bridgeProbe+beforeBoot);
}
{
  const workspaceProbe=`  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🧵️turn-dispatch/workspace-clipboard.ts"),async route=>{
    const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
    const response=await route.fetch({headers});let body=await response.text();
    const marker="for (const write of writers) if (write(decoded.clipboardWrite.fragment)) return false;";
    assert.equal(body.split(marker).length,2,"Workspace clipboard trace anchor changed");
    body=body.replace(marker,'(globalThis.__rasterClipboardWrites??=[]).push(decoded.clipboardWrite.fragment); globalThis.__rasterClipboardFragment=decoded.clipboardWrite.fragment; '+marker);
    await route.fulfill({response,body});
  });\n`;
  source=source.replace(beforeBoot,workspaceProbe+beforeBoot);
}
const anchor='  await imported.panel.click();\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {';
assert.equal(source.split(anchor).length,2,"Imported layer hook changed");source=source.replace(anchor,'  await imported.panel.click();\n'+stage+'\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {');
if(process.env.RASTER_SKIP_ACTIVE_ARTIFACT_CLICK === "1") {
  source=source.replace('  await imported.panel.click();','  if (await imported.panel.getAttribute("data-active") !== "true" || !(await imported.row.isVisible())) await imported.panel.click();');
  source=source.replace('    await panel.panel.click();','    if (await panel.panel.getAttribute("data-active") !== "true" || !(await panel.row.isVisible())) await panel.panel.click();');
}
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[CLIPBOARD] anchors and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass candidate URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE=large?"512":"32";process.env.RASTER_RESIZE_ASYMMETRIC="1";
if(large){process.env.RASTER_WORKFLOW_DIAGNOSTIC_COMPRESSED="1";process.env.RASTER_WORKFLOW_IMPORT_TIMEOUT="150000";}
await plugin({name:"raster-clipboard-acceptance",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
