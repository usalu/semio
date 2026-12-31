/** 👁️ Exercises a pinned Draw editor's raster continuity during a two-image camera handoff. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {mkdir,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
import {navigatePagesReleaseV1,preflightPagesPinV1} from "./pages-smoke-pin-dec30.mjs";
import {detailSizes,fixture,inspectRasterHandoff,installRasterHandoffProbe,locateRasterHandoff,makeRasterHandoff,rasterHandoffControls,rasterHandoffPan,scene} from "./draw-raster-handoff-oracle-dec30.mjs";

const [origin,locale,outputArg,wasm,version,manifestSha256]=process.argv.slice(2);
assert(origin&&["en","de"].includes(locale)&&outputArg&&[wasm,version,manifestSha256].every(value=>/^[a-f0-9]{64}$/.test(value??"")),"Expected exact Pages and Wasm pins");
const output=resolve(outputArg);
assert(join(output,"raster-handoff.json").length<=256,"output path too long");
await mkdir(output,{recursive:true});
const {svg,refs}=await makeRasterHandoff();
const controls=await rasterHandoffControls(refs);
assert(controls.every(check=>!check.preview.accepted&&check.detail.accepted),"Independent raster controls failed");

const url=new URL(origin);
assert(url.pathname.endsWith("/"));
url.searchParams.set("plugin","draw");
url.searchParams.set("lang",locale);
const pin=await preflightPagesPinV1(url.href,version,fetch,{manifestSha256});
const receiptUrl=new URL("🔌️plugin-modules/🖍️draw/🧾️receipt.json".split("/").map(encodeURIComponent).join("/"),url);
async function checkReceipt(){
 const response=await fetch(receiptUrl);
 assert(response.ok,"Draw receipt missing");
 assert.equal((await response.json()).wasmSha256,wasm,"served Draw component mismatch");
}
await checkReceipt();

const tests=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require=createRequire(join(tests,"🟦️.mjs"));
const {openCommandRow}=await import(pathToFileURL(join(tests,"🎛️commands.mjs")).href);
const shared=require(join(tests,"🔣️.json"));
const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH??=repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const {chromium}=require("playwright");
const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
const viewport={width:1600,height:1000};
const context=await browser.newContext({locale,viewport,deviceScaleFactor:1,serviceWorkers:"block"});
await context.addInitScript(installRasterHandoffProbe,detailSizes);
const page=await context.newPage();
const input=await context.newCDPSession(page);
async function deviceScale(dpr){
 await input.send("Emulation.setDeviceMetricsOverride",{...viewport,deviceScaleFactor:dpr,mobile:false});
 await page.waitForFunction(value=>Math.abs(devicePixelRatio-value)<1e-6,dpr);
}
const report={locale,version,wasm,manifestSha256,controls,errors:[],phase:"load"};
page.on("pageerror",error=>report.errors.push(String(error)));
page.on("console",message=>{if(message.type()==="error")report.errors.push(message.text());});
const readGate=()=>page.evaluate(()=>({requests:[...globalThis.__drawRasterHandoff.requests],released:globalThis.__drawRasterHandoff.released}));
const canvas=page.locator('[data-surface-role="editor"]:visible canvas:visible').first();
const positions=async()=>locateRasterHandoff(await canvas.screenshot({scale:"css",timeout:10000}));
async function until(read,accept,label,timeout=60000){
 const deadline=Date.now()+timeout;
 do{const state=await read();if(accept(state))return state;await delay(100);}while(Date.now()<deadline);
 throw new Error(label);
}
async function pan(box,dx,dy){
 for(const {from,to} of rasterHandoffPan(box,dx,dy)){
  assert(await canvas.evaluate((surface,points)=>points.every(([x,y])=>document.elementFromPoint(x,y)===surface),[from,to]),"Pan must stay in the canvas");
  await page.mouse.move(...from);
  await page.mouse.down({button:"middle"});
  try{await page.mouse.move(...to,{steps:5});}finally{await page.mouse.up({button:"middle"});}
 }
}
async function center(box,marker){await pan(box,box.width/2-marker.x,box.height/2-marker.y);}
async function capture(box,point,dpr,index){
 const width=fixture.region.width*fixture.scale/dpr,height=fixture.region.height*fixture.scale/dpr;
 const clip={x:Math.round((box.x+point.x-width/2)*dpr)/dpr,y:Math.round((box.y+point.y-height/2)*dpr)/dpr,width,height};
 assert(clip.x>=box.x&&clip.y>=box.y&&clip.x+width<=box.x+box.width&&clip.y+height<=box.y+box.height,"Capture must fit on the canvas");
 const bytes=await page.screenshot({clip,scale:"device"});
 return {bytes,score:await inspectRasterHandoff(bytes,index,refs)};
}
try{
 await page.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
 await navigatePagesReleaseV1(page,url.href,pin,"raster-handoff");
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:300000});
 assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"),"draw");
 await canvas.waitFor({state:"visible",timeout:60000});
 report.phase="import";
 const row=await openCommandRow(page,{...shared.exportCommand,command:"importDocument"});
 const [chooser]=await Promise.all([page.waitForEvent("filechooser",{timeout:30000}),row.click()]);
 await chooser.setFiles({name:"raster-handoff.svg",mimeType:"image/svg+xml",buffer:svg});
 await canvas.click({position:{x:10,y:10}});
 await page.keyboard.press("Escape");
 const fit=await until(async()=>{
  await page.keyboard.press("Shift+1");
  await delay(400);
  return positions();
 },points=>points.every(Boolean),"Both SVG images must be visible after fit");
 const box=await canvas.boundingBox();
 assert(box);
 const fitScale=(fit[1].y-fit[0].y)/scene.separation;
 assert(fitScale>0&&fitScale<.5,"Fit must keep the original image below the refinement threshold");
 await center(box,fit[0]);
 const zoomSteps=Math.ceil(Math.log(scene.minimumCssPixelsPerUnit/fitScale)/Math.log(scene.enlargement));
 assert(zoomSteps>0&&zoomSteps<16);
 await deviceScale(.23);
 for(let index=0;index<zoomSteps;index++){await page.keyboard.press("ControlOrMeta+Equal");await delay(200);}
 const [a]=await until(positions,([first,second])=>first?.scale>=scene.minimumCssPixelsPerUnit-.06&&!second,"Only the first image must be visible after zoom");
 await center(box,a);
 const cssScale=fitScale*scene.enlargement**zoomSteps;
 const dpr=scene.qualityPixelsPerUnit/cssScale;
 assert((await readGate()).requests.every(count=>count===0),"An image requested detail before the DPR change");
 await deviceScale(dpr);
 report.phase="hold-first";
 await until(readGate,gate=>gate.requests[0]>0&&!gate.released,"First image did not request detail");
 const [first]=await until(positions,([visible,hidden])=>visible&&!hidden,"Expected only the first image");
 const baseline=await capture(box,first,dpr,0);
 assert(!baseline.score.accepted&&baseline.score.fiducialRmse<=fixture.maxFiducialRmse,"First image must stay visible at preview detail");
 await writeFile(join(output,"first-preview.png"),baseline.bytes);
 report.phase="pan-to-second";
 const calibratedScale=first.scale;
 await pan(box,0,-scene.separation*calibratedScale);
 const [,second]=await until(positions,([hidden,visible])=>!hidden&&visible,"The camera must reach the second image");
 await center(box,second);
 const [,point]=await until(positions,([hidden,visible])=>!hidden&&visible,"Second image must remain visible");
 await until(readGate,gate=>gate.requests[1]>0&&!gate.released,"Second image did not request refinement while the first decode was held");
 const sharp=await until(()=>capture(box,point,dpr,1),shot=>shot.score.accepted,"The second image must sharpen while the first decode is held");
 assert.equal((await readGate()).released,false);
 await page.evaluate(()=>globalThis.__drawRasterHandoff.release());
 await writeFile(join(output,"second-sharp.png"),sharp.bytes);
 await delay(500);
 const after=await capture(box,point,dpr,1);
 assert(after.score.accepted,"Late first-image completion degraded the visible second image");
 assert.deepEqual(report.errors,[]);
 await checkReceipt();
 Object.assign(report,{phase:"passed",passed:true,zoomSteps,dpr,baseline:baseline.score,second:sharp.score,after:after.score,gate:await readGate()});
}catch(error){
 report.passed=false;
 report.failure=String(error?.stack??error);
 await page.screenshot({path:join(output,"raster-handoff-failure.png"),timeout:5000}).catch(()=>{});
 throw error;
}finally{
 await page.evaluate(()=>globalThis.__drawRasterHandoff?.release()).catch(()=>{});
 await writeFile(join(output,"raster-handoff.json"),JSON.stringify(report,null,2));
 await context.close();
 await browser.close();
}
