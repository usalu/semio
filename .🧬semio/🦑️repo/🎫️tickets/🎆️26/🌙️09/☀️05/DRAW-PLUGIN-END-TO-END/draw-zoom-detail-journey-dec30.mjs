/** 🔍️ Real Draw image import and visible zoom-refinement journey. Requires an explicitly pinned served component receipt. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import sharp from "sharp";
import { fixture, sourcePixels, makeReferences, makeCapture, inspectCapture } from "./draw-zoom-detail-oracle-dec30.mjs";
import { preflightPagesPinV1, navigatePagesReleaseV1 } from "./pages-smoke-pin-dec30.mjs";
import { openCommandForm } from "./command-panel-28.mjs";
import { displayScaleAnchorsV1, assertDisplayScaleViewV1 } from "./draw-display-scale-oracle-dec30.mjs";

const [origin, locale, outputArg, expectedWasm, releaseVersion, manifestSha256] = process.argv.slice(2);
assert(origin && ["en","de"].includes(locale) && outputArg && [expectedWasm,releaseVersion,manifestSha256].every(value=>/^[a-f0-9]{64}$/.test(value ?? "")), "usage: <origin> <en|de> <generated-output-directory> <expected-wasm-sha256> <release-version> <manifest-sha256>");
const displayScaleOnly=process.argv.slice(8).includes("--display-scale-only");
const output=resolve(outputArg); assert(join(output,"zoom-detail-sharp.png").length<=256,"output path too long"); await mkdir(output,{recursive:true});
const refs=await makeReferences(), previewControl=await inspectCapture(await makeCapture(refs.preview),refs), qualityControl=await inspectCapture(await makeCapture(refs.quality),refs);
assert.equal(previewControl.accepted,false,"2048 control must be refused"); assert.equal(qualityControl.accepted,true,"3072 control must pass");
const url=new URL(origin); url.searchParams.set("plugin","draw");url.searchParams.set("lang",locale);
const receiptUrl=new URL("🔌️plugin-modules/🖍️draw/🧾️receipt.json".split("/").map(encodeURIComponent).join("/"),url);
const receipt=async()=>{const response=await fetch(receiptUrl);assert(response.ok,`receipt HTTP ${response.status}`);const value=await response.json();assert.equal(value.wasmSha256,expectedWasm,"served Draw component mismatch");return value.wasmSha256;};
assert(url.pathname.endsWith("/"),"origin must end with /");const pin=await preflightPagesPinV1(url.href,releaseVersion,fetch,{manifestSha256});await receipt();
const require=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");const {chromium}=require("playwright");
const dpr=4/(1.25**6), initialDpr=displayScaleOnly?dpr*fixture.displayScale.baselineFactor:dpr; const browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
const context=await browser.newContext({locale,viewport:{width:1600,height:1000},deviceScaleFactor:initialDpr,serviceWorkers:"block"});
await context.addInitScript(() => {
 const original=HTMLImageElement.prototype.decode;let release;const gate=new Promise(resolve=>{release=resolve});const state={held:0,preview:0,released:false,release:()=>{state.released=true;release();}};
 const input={count:0};Object.defineProperty(globalThis,"__drawInputWatch",{value:input});
 for(const name of ["keydown","pointerdown","pointermove","pointerup","wheel","touchstart","touchmove","touchend"])globalThis.addEventListener(name,()=>input.count++,true);
 Object.defineProperty(globalThis,"__drawQualityGate",{value:state});
 HTMLImageElement.prototype.decode=async function(){const src=this.currentSrc||this.src;let matches=false;
  if(src.startsWith("data:image/png;base64,")){try{const bytes=atob(src.slice(22,70));const word=at=>((bytes.charCodeAt(at)*0x1000000)+(bytes.charCodeAt(at+1)<<16)+(bytes.charCodeAt(at+2)<<8)+bytes.charCodeAt(at+3))>>>0;if(bytes.length>=24&&word(16)===2048&&word(20)===64)state.preview++;matches=bytes.length>=24&&word(16)===3072&&word(20)===96;}catch{}}
  if(matches&&!state.released){state.held++;await gate;} return original.call(this);
 };
});
const page=await context.newPage();
const faults=[];page.on("pageerror",error=>faults.push(String(error)));page.on("console",message=>{if(message.type()==="error")faults.push(message.text());});
const report={wasm:expectedWasm,locale,dpr,initialDpr,displayScaleOnly,previewControl,qualityControl,frames:[],faults};
let metricsClient;
try {
 await page.routeWebSocket(address=>address.host===url.host && address.searchParams.has("token"),()=>undefined);
 await navigatePagesReleaseV1(page,url.href,pin,"zoom-detail");await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:300000});
 assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"),"draw","Draw boot failed");
 const surface=page.locator('[data-surface-role="editor"]:visible').filter({has:page.locator("canvas:visible")}).first();await surface.waitFor({state:"visible",timeout:60000});
 await page.locator('[id="playground.navbar.fixture"]').first().click();await page.getByRole("option",{name:locale==="de"?"Leere Zeichnung":"Blank Drawing",exact:true}).click();
 const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');if(!await status.isVisible().catch(()=>false))await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
 const count=async()=>{const text=await status.textContent();const m=text?.match(/(\d+) (?:layers?|Ebenen?)/);return m?Number(m[1]):null;};
 await page.waitForFunction(()=>{const t=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent??"";return /0 (?:layers?|Ebenen?)/.test(t)},undefined,{timeout:60000});
 const form=await openCommandForm(page,"addLayer");await form.arg("kind").click();await page.getByRole("option",{name:locale==="de"?"Bild":"Image",exact:true}).click();
 const chooser=page.waitForEvent("filechooser",{timeout:30000});await form.execute.click();const png=await sharp(sourcePixels(),{raw:{width:fixture.width,height:fixture.height,channels:3}}).png().toBuffer();
 const decoded=await sharp(png).raw().toBuffer();assert(decoded.equals(refs.source),"independent source decode mismatch");await (await chooser).setFiles({name:"zoom-detail.png",mimeType:"image/png",buffer:png});
 const limit=Date.now()+120000;while(Date.now()<limit && await count()!==1)await delay(250);assert.equal(await count(),1,"imported image layer missing");
 const canvas=surface.locator("canvas:visible").first();await canvas.waitFor({state:"visible"});await canvas.click({position:{x:10,y:10}});await page.keyboard.press("Escape");
 await page.keyboard.press("Shift+1");await delay(1000);await page.keyboard.press("ControlOrMeta+0");await delay(500);
 for(let i=0;i<6;i++){await page.keyboard.press("ControlOrMeta+Equal");await delay(250);}
 const bounds=await canvas.boundingBox();assert(bounds,"canvas missing");const w=fixture.region.width*fixture.scale/dpr,h=fixture.region.height*fixture.scale/dpr;
 const clip={x:Math.round((bounds.x+bounds.width/2)*dpr-fixture.region.width*fixture.scale/2)/dpr,y:Math.round((bounds.y+bounds.height/2)*dpr-fixture.region.height*fixture.scale/2)/dpr,width:w,height:h};
 assert(clip.x>=bounds.x&&clip.y>=bounds.y&&clip.x+w<=bounds.x+bounds.width&&clip.y+h<=bounds.y+bounds.height,"capture does not fit canvas");
 if(displayScaleOnly){
  await page.waitForFunction(()=>globalThis.__drawQualityGate?.preview>0,undefined,{timeout:60000});
  const before=await page.evaluate(()=>({dpr:devicePixelRatio,width:innerWidth,height:innerHeight,scale:visualViewport?.scale,input:globalThis.__drawInputWatch.count,preview:globalThis.__drawQualityGate.preview,held:globalThis.__drawQualityGate.held}));
  assert(Math.abs(before.dpr-initialDpr)<0.0001 && before.held===0,"A lower-DPR preview must be decoded before the metrics change");
  const beforeBox=await canvas.boundingBox(),beforePixels=await page.screenshot({clip,scale:"css"});
  const lowPixels=await page.screenshot({clip,scale:"device"}),lowSize=await sharp(lowPixels).metadata();
  assert(Math.abs(lowSize.width-fixture.region.width*fixture.scale*fixture.displayScale.baselineFactor)<=1 && Math.abs(lowSize.height-fixture.region.height*fixture.scale*fixture.displayScale.baselineFactor)<=1,"Lower-DPR capture has an unexpected device-pixel extent");
  const normalized=await sharp(lowPixels).resize(fixture.region.width*fixture.scale,fixture.region.height*fixture.scale,{kernel:"nearest"}).png().toBuffer();
  const lowScore=await inspectCapture(normalized,refs);assert.equal(lowScore.accepted,false,"The starting frame must not already be full-detail");
  const anchors=await displayScaleAnchorsV1(beforePixels);
  await writeFile(join(output,"display-scale-before.png"),beforePixels);
  metricsClient=await context.newCDPSession(page);
  await metricsClient.send("Emulation.setDeviceMetricsOverride",{width:1600,height:1000,deviceScaleFactor:dpr,mobile:false});
  await page.waitForFunction(value=>Math.abs(devicePixelRatio-value)<0.0001,dpr,{timeout:30000});
  await page.waitForFunction(()=>globalThis.__drawQualityGate?.held>0,undefined,{timeout:60000});
  const after=await page.evaluate(()=>({dpr:devicePixelRatio,width:innerWidth,height:innerHeight,scale:visualViewport?.scale,input:globalThis.__drawInputWatch.count,preview:globalThis.__drawQualityGate.preview,held:globalThis.__drawQualityGate.held}));
  const afterBox=await canvas.boundingBox();
  assert(beforeBox&&afterBox&&["x","y","width","height"].every(key=>Math.abs(beforeBox[key]-afterBox[key])<0.1),"CSS canvas bounds changed during display-scale update");
  assert.deepEqual([after.width,after.height,after.scale,after.input],[before.width,before.height,before.scale,before.input],"Viewport or user input changed during display-scale update");
  const heldPixels=await page.screenshot({clip,scale:"css"}),heldAnchors=await displayScaleAnchorsV1(heldPixels);
  const shifts=assertDisplayScaleViewV1(anchors,heldAnchors);
  await writeFile(join(output,"display-scale-held.png"),heldPixels);
  report.displayScale={before,after,beforeBox,afterBox,lowScore,anchors,heldAnchors,shifts};
 }
 await page.waitForFunction(()=>globalThis.__drawQualityGate?.held>0,undefined,{timeout:60000});
 const baselineDeadline=Date.now()+15000;let baseline=null;
 do {const image=await page.screenshot({clip,scale:"device"});const score=await inspectCapture(image,refs);report.frames.push(score);
  if(!score.accepted && score.fiducialRmse<=fixture.maxFiducialRmse && score.contrast<fixture.minimumContrast){baseline=score;await writeFile(join(output,"zoom-detail-before.png"),image);break;}await delay(200);
 }while(Date.now()<baselineDeadline);
 assert(baseline,"no correctly aligned lower-detail baseline while 3072 decode was held");
 await page.evaluate(()=>globalThis.__drawQualityGate.release());
 const deadline=Date.now()+60000;let accepted=null;
 do {const image=await page.screenshot({clip,scale:"device"});const score=await inspectCapture(image,refs);report.frames.push(score);
  if(score.accepted && score.contrast-baseline.contrast>=fixture.minimumContrastGain){accepted=score;await writeFile(join(output,"zoom-detail-sharp.png"),image);break;}await delay(250);
 }while(Date.now()<deadline);
 assert(accepted,"no sharper image frame observed after releasing 3072 decode");
 if(displayScaleOnly){
  const final=await page.evaluate(()=>({dpr:devicePixelRatio,width:innerWidth,height:innerHeight,scale:visualViewport?.scale,input:globalThis.__drawInputWatch.count}));
  const held=report.displayScale.after;
  assert.deepEqual([final.dpr,final.width,final.height,final.scale,final.input],[held.dpr,held.width,held.height,held.scale,held.input],"An input or viewport change occurred after display-scale update");
  const finalAnchors=await displayScaleAnchorsV1(await page.screenshot({clip,scale:"css"}));
  report.displayScale.final=final;report.displayScale.finalShifts=assertDisplayScaleViewV1(report.displayScale.anchors,finalAnchors);
 }
 assert.deepEqual(faults,[],"page errors during journey");await receipt();report.passed=true;
} catch(error){report.passed=false;report.failure=String(error?.stack??error);throw error;} finally {await page.evaluate(()=>globalThis.__drawQualityGate?.release()).catch(()=>{});await writeFile(join(output,"zoom-detail-report.json"),JSON.stringify(report,null,2));await metricsClient?.detach().catch(()=>{});await context.close();await browser.close();}
