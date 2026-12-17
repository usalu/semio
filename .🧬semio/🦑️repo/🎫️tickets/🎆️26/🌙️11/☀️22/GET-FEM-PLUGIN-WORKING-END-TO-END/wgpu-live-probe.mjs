import { chromium } from "playwright";
import { createHash } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { chromiumWebGpu } from "../../../🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/browser-webgpu-launch.mjs";
const result = { errors: [], responses: [] };
const browser = await chromium.launch(chromiumWebGpu);
try {
 const page = await browser.newPage({locale:"en-US",viewport:{width:1440,height:900}});
 await page.addInitScript(() => { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); window.probeBatches=[]; const original=Worker.prototype.postMessage; Worker.prototype.postMessage=function(message,...rest){if(message?.kind==="batch") window.probeBatches.push({kind:message.kind,events:message.events.map(({kind,x,y,deltaX,deltaY,button,modifiers,pointerId})=>({kind,x,y,deltaX,deltaY,button,modifiers,pointerId}))});return original.call(this,message,...rest)}; window.probeEvents=[]; for (const type of ["pointerdown","pointermove","pointerup","wheel","gotpointercapture"]) addEventListener(type,e=>window.probeEvents.push({type,target:e.target?.tagName,id:e.target?.id,x:e.clientX,y:e.clientY,button:e.button,deltaY:e.deltaY,defaultPrevented:e.defaultPrevented}),false); });
 page.on("pageerror",e=>result.errors.push(e.message));
 page.on("console",m=>{if(m.type()==="error") result.errors.push(m.text())});
 page.on("response",r=>{if(/renderer-modules|receipt.json/.test(r.url())) result.responses.push({url:r.url(),status:r.status()})});
 await page.goto("http://127.0.0.1:6195/?plugin=fem3d",{waitUntil:"domcontentloaded",timeout:60000});
 await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().waitFor({state:"attached",timeout:180000});
 result.beacon=await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().evaluate(e=>({...e.dataset}));
 const end=Date.now()+180000;
 while(Date.now()<end){
  result.state=await page.evaluate(async()=>{const i=window.semioWgpuIntrospection;if(!i)return null;const [f,c,m]=await Promise.all([i.dumpFrameStats(),i.dumpChrome(),i.dumpMeshStats()]);return f&&c&&m?{frame:JSON.parse(f),chrome:JSON.parse(c),mesh:JSON.parse(m)}:null});
  const s=result.state; if(s?.frame.sceneInstances>0 && s.chrome.generation>0 && s.chrome.hits.some(h=>h.kind==="World3d"&&h.windowId)){result.structures=await page.evaluate(async ids=>Promise.all(ids.map(async id=>JSON.parse(await window.semioWgpuIntrospection.dumpStructure(id)))),[...new Set(s.chrome.hits.filter(h=>h.kind==="World3d"&&h.windowId).map(h=>h.windowId))]);break}
  if(result.errors.some(e=>/worker-(frame|runtime)-failed/.test(e)))break;
  await page.waitForTimeout(500);
 }
 if (result.structures) {
  const hash = b => createHash("sha256").update(b).digest("hex");
  result.target = await page.evaluate(() => {const e=document.elementFromPoint(350,400);return {tag:e?.tagName,id:e?.id,outer:e?.outerHTML?.slice(0,300)}});
  const canvas = page.locator("canvas#semio-wgpu-canvas");
  result.beforeHash = hash(await canvas.screenshot());
  const before = result.state.chrome.actions ?? [];
  await page.mouse.move(350, 400);
  await page.keyboard.down("Alt"); await page.mouse.down({button:"right"}); await page.mouse.move(440, 450, {steps: 12}); await page.mouse.up({button:"right"}); await page.keyboard.up("Alt"); await page.waitForTimeout(3000); result.dragMesh = JSON.parse(await page.evaluate(() => window.semioWgpuIntrospection.dumpMeshStats())); await page.mouse.wheel(0,-600);
  await page.waitForTimeout(10000);
  result.afterHash = hash(await canvas.screenshot());
  result.afterChrome = JSON.parse(await page.evaluate(() => window.semioWgpuIntrospection.dumpChrome())); result.afterMesh = JSON.parse(await page.evaluate(() => window.semioWgpuIntrospection.dumpMeshStats()));
  result.events = await page.evaluate(() => ({events:window.probeEvents,batches:window.probeBatches}));
  result.newActions = (result.afterChrome.actions ?? []).filter(a => a.seq > Math.max(0,...before.map(b=>b.seq)));
 }
} catch(e){result.failure=String(e)} finally {await writeFile(new URL("./🗑️generated/wgpu-wire-probe.json",import.meta.url),JSON.stringify(result,null,2));await browser.close()}
console.log(JSON.stringify({beacon:result.beacon,frame:result.state?.frame,windows:result.state?.chrome?.hits?.filter(h=>h.kind==="World3d").length,structures:result.structures?.map(s=>s.nodes?.length),errors:result.errors,failure:result.failure}));







