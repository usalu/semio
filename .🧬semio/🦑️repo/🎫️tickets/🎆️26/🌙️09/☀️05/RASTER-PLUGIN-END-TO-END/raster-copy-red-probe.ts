import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const once=(needle:string,replacement:string)=>{assert.equal(source.split(needle).length,2,"Changed anchor: "+needle);source=source.replace(needle,replacement)};
const pageAnchor='  const page = await (await browser.newContext(options)).newPage();';
once(pageAnchor,pageAnchor+`
 await page.addInitScript(()=>{
   const writes:unknown[]=[]; Object.defineProperty(globalThis,"__clipboardProbeWrites",{value:writes});
   Object.defineProperty(navigator,"clipboard",{configurable:true,value:{
     writeText:async(text:string)=>{writes.push({kind:"text",text})},readText:async()=>"",
     write:async(items:unknown[])=>{writes.push({kind:"items",count:items.length})},read:async()=>[]
   }});
 });
`);
const traceAnchor='  await recordBrowserDiagnostics(page);';
once(traceAnchor,`
 await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🧵️turn-dispatch/workspace-clipboard.ts"),async route=>{
   const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
   const response=await route.fetch({headers});let body=await response.text();
   const marker="for (const write of writers) if (write(decoded.clipboardWrite.fragment)) return false;";
   assert.equal(body.split(marker).length,2,"Workspace clipboard trace anchor changed");
   body=body.replace(marker,'(globalThis.__copyProbeWorkspace ??= []).push(decoded.clipboardWrite.fragment); '+marker);
   await route.fulfill({response,body});
 });
 await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🖱️shell-actions/🟦️.ts"),async route=>{
   const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
   const response=await route.fetch({headers});let body=await response.text();
   const marker="const requestedWindowId = inputActionWindowV1(requested, activeWindowIdRef.current);";
   assert.equal(body.split(marker).length,2,"Shell trace anchor changed");
   body=body.replace(marker,marker+' if(requested.action === "copy") (globalThis.__copyProbeTrace ??= []).push({kind:"shell-enter",time:performance.now()});');
   await route.fulfill({response,body});
 });
`+traceAnchor);
const anchor='  await imported.panel.click();\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {';
once(anchor,`
  await imported.panel.click();
 {
   const editor=surface.getByRole("application",{name:"Image editor"});await editor.focus();await page.keyboard.press("m");
   await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
   for(let i=0;i<6;i++)await page.keyboard.press("Shift+ArrowRight");
   for(let i=0;i<4;i++)await page.keyboard.press("Shift+ArrowDown");
   await page.keyboard.press("Enter");
   await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});
   const command=page.getByRole("button",{name:"Command",exact:true});
   if(await command.isVisible()){if(await command.getAttribute("aria-pressed")!=="true")await command.click()}else await unfoldActionsRail(page);
   const edit=page.getByText("Edit",{exact:true}).filter({visible:true}).first();if(await edit.isVisible())await edit.click();
   const copy=page.getByText("Copy",{exact:true}).filter({visible:true}).first();
   await copy.waitFor({state:"visible",timeout:10000});
   console.log("[COPY CONTROL]",await copy.evaluate(el=>el.outerHTML));
   await copy.click();
   await page.waitForTimeout(3000);
   const result=await page.evaluate(()=>({trace:(globalThis as any).__copyProbeTrace??[],writes:(globalThis as any).__clipboardProbeWrites??[],workspace:(globalThis as any).__copyProbeWorkspace??[],notices:[...document.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent?.trim()).filter(Boolean)}));
   console.log("[COPY OBSERVATION]",JSON.stringify(result));
   assert(result.trace.length,"RED: Copy did not reach shell dispatcher");
   assert(result.workspace.length,"RED: Copy produced no observed workspace ClipboardWrite; inspect notices and trace");
   console.log("[STAGE] Copy emitted clipboard write");
   await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
 }
`+anchor.slice(anchor.indexOf("  if")));
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[COPY] anchors and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the managed React address");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"copy-probe",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}))}});
await import(target);
