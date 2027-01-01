/** 👁️ Pinned real-Draw offscreen-to-visible raster demand journey. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {mkdir,writeFile} from "node:fs/promises";
import {resolve,join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import sharp from "sharp";
import {fixture,sourcePixels,makeReferences,makeCapture,inspectCapture} from "./draw-zoom-detail-oracle-dec30.mjs";
import {displayScaleAnchorsV1,assertDisplayScaleViewV1} from "./draw-display-scale-oracle-dec30.mjs";
import {preflightPagesPinV1,navigatePagesReleaseV1} from "./pages-smoke-pin-dec30.mjs";
import {openCommandForm} from "./command-panel-28.mjs";
import {assertDrawSvgImageExport} from "./pages-draw-svg-image-proof-dec30.mjs";
import {assertDrawSvgImportRasterV1} from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/📥️svg-roundtrip.mjs";
import svgFixture from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json" with {type:"json"};
import drawFixture from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json" with {type:"json"};
import {visiblePanePlanV1} from "./draw-visible-pane-plan-dec30.mjs";
import {countFiducialsV1} from "./draw-fiducial-count-jan01.mjs";
import planFixture from "./draw-visible-pane-plan-dec30.json" with {type:"json"};

const [origin,locale,outputArg,expectedWasm,releaseVersion,manifestSha256]=process.argv.slice(2);
assert(origin&&["en","de"].includes(locale)&&outputArg&&[expectedWasm,releaseVersion,manifestSha256].every(value=>/^[a-f0-9]{64}$/.test(value??"")),"usage: <origin/> <en|de> <generated-output> <wasm-sha256> <release-version> <manifest-sha256>");
const output=resolve(outputArg);assert(join(output,"visible-pane-report.json").length<=256,"output path too long");await mkdir(output,{recursive:true});
const refs=await makeReferences(),preview=await inspectCapture(await makeCapture(refs.preview),refs),detail=await inspectCapture(await makeCapture(refs.quality),refs);
assert(!preview.accepted&&detail.accepted,"independent image controls failed");
const url=new URL(origin);assert(url.pathname.endsWith("/"));url.searchParams.set("plugin","draw");url.searchParams.set("lang",locale);
const receiptUrl=new URL("🔌️plugin-modules/🖍️draw/🧾️receipt.json".split("/").map(encodeURIComponent).join("/"),url);
const receipt=async()=>{const response=await fetch(receiptUrl);assert(response.ok);const value=await response.json();assert.equal(value.wasmSha256,expectedWasm,"served Draw component mismatch");};
const pin=await preflightPagesPinV1(url.href,releaseVersion,fetch,{manifestSha256});await receipt();
const require=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH??=repoCacheDirectory(process.cwd(),"tools","ms-playwright");const {chromium}=require("playwright");
const dpr=4/(1.25**planFixture.zoomSteps),browser=await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]});
const context=await browser.newContext({locale,viewport:{width:1600,height:1000},deviceScaleFactor:planFixture.initialDpr,serviceWorkers:"block"});
await context.addInitScript(()=>{
 const decode=HTMLImageElement.prototype.decode;let release;const gate=new Promise(resolve=>{release=resolve;});
 const state={preview:0,detail:0,released:false,input:0,release:()=>{state.released=true;release();}};
 Object.defineProperty(globalThis,"__drawVisiblePaneGate",{value:state});
 for(const name of ["keydown","pointerdown","pointermove","pointerup","wheel","touchstart","touchmove","touchend"])globalThis.addEventListener(name,()=>state.input++,true);
 HTMLImageElement.prototype.decode=async function(){const src=this.currentSrc||this.src;let high=false;
  if(src.startsWith("data:image/png;base64,"))try{const bytes=atob(src.slice(22,70));const word=at=>((bytes.charCodeAt(at)*0x1000000)+(bytes.charCodeAt(at+1)<<16)+(bytes.charCodeAt(at+2)<<8)+bytes.charCodeAt(at+3))>>>0;
   if(bytes.length>=24&&word(16)===2048&&word(20)===64)state.preview++;
   high=bytes.length>=24&&word(16)===3072&&word(20)===96;
  }catch{}
  if(high){state.detail++;if(!state.released)await gate;}return decode.call(this);
 };
});
const page=await context.newPage(),cdp=await context.newCDPSession(page),faults=[],report={locale,wasm:expectedWasm,releaseVersion,manifestSha256,dpr,faults,frames:[]};
const state=()=>page.evaluate(()=>({preview:globalThis.__drawVisiblePaneGate.preview,detail:globalThis.__drawVisiblePaneGate.detail,input:globalThis.__drawVisiblePaneGate.input,dpr:devicePixelRatio,width:innerWidth,height:innerHeight}));
async function fiducialCounts(png){
 const {data,info}=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 return countFiducialsV1(data,fixture.fiducials,fixture.displayScale.colorTolerance);
}
async function pan(step,canvas){
 assert(await canvas.evaluate((element,points)=>points.every(([x,y])=>document.elementFromPoint(x,y)===element),[step.from,step.to]),"pan endpoints must hit the visible canvas");
 await page.mouse.move(...step.from);await page.mouse.down({button:"middle"});
 try{await page.mouse.move(...step.to,{steps:12});}finally{await page.mouse.up({button:"middle"});}
}
async function openDrawing(target,phase){
 target.on("pageerror",error=>faults.push(String(error)));
 target.on("console",message=>{if(message.type()==="error")faults.push(message.text());});
 await target.routeWebSocket(address=>address.host===url.host&&address.searchParams.has("token"),()=>undefined);
 await navigatePagesReleaseV1(target,url.href,pin,phase);
 await target.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:300000});
 assert.equal(await target.locator("html").getAttribute("data-semio-os-ready"),"draw");
 const surface=target.locator('[data-surface-role="editor"]:visible').filter({has:target.locator("canvas:visible")}).first();
 await surface.waitFor({state:"visible",timeout:60000});
 return surface;
}
async function expectLayers(target,count){
 const status=target.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
 if(!await status.isVisible())await target.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click();
 await target.waitForFunction(expected=>{
  const text=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent??"";
  const layers=Number(text.match(/(?:^|\s)(\d+) (?:layers?|Ebenen?)/)?.[1]);
  return layers===expected;
 },count,{timeout:60000});
}
try{
 const surface=await openDrawing(page,"visible-pane-raster");
 await page.locator('[id="playground.navbar.fixture"]').first().click();
 await page.getByRole("option",{name:drawFixture.blankExample.labels[locale],exact:true}).click();
 await expectLayers(page,0);
 const form=await openCommandForm(page,"addLayer");await form.arg("kind").click();await page.getByRole("option",{name:locale==="de"?"Bild":"Image",exact:true}).click();
 const chooser=page.waitForEvent("filechooser",{timeout:30000});await form.execute.click();
 const png=await sharp(sourcePixels(),{raw:{width:fixture.width,height:fixture.height,channels:3}}).png().toBuffer();assert((await sharp(png).raw().toBuffer()).equals(refs.source));
 await (await chooser).setFiles({name:"visible-pane.png",mimeType:"image/png",buffer:png});
 await page.waitForFunction(()=>/1 (?:layers?|Ebenen?)/.test(document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent??""),undefined,{timeout:120000});
 const canvas=surface.locator("canvas:visible").first();await canvas.waitFor({state:"visible"});await canvas.click({position:{x:10,y:10}});await page.keyboard.press("Escape");
 await page.keyboard.press("Shift+1");await delay(1000);await page.keyboard.press("ControlOrMeta+0");await delay(500);
 await page.waitForFunction(()=>globalThis.__drawVisiblePaneGate.preview>0,undefined,{timeout:60000});
 const box=await canvas.boundingBox();assert(box,"canvas missing");const markerHeight=fixture.height*(planFixture.zoomFactor**planFixture.zoomSteps),plan=visiblePanePlanV1(box,markerHeight,planFixture);
 const atStart=await state(),visibleCounts=await fiducialCounts(await canvas.screenshot({scale:"css"}));
 assert.equal(atStart.detail,0,"detail was requested before the image was moved out of view");assert(visibleCounts.every(count=>count>=1),"the reference must start visibly centred");
 await pan(plan.hide,canvas);
 for(let i=0;i<planFixture.zoomSteps;i++){await page.keyboard.press("ControlOrMeta+Equal");await delay(250);}
 const beforeScale=await state(),offscreenCounts=await fiducialCounts(await canvas.screenshot({scale:"css"}));
 assert(offscreenCounts.every(count=>count===0),"the image reference must be entirely outside the viewport");
 await cdp.send("Emulation.setDeviceMetricsOverride",{width:1600,height:1000,deviceScaleFactor:dpr,mobile:false});
 await page.waitForFunction(expected=>Math.abs(devicePixelRatio-expected)<1e-6,dpr,{timeout:10000});
 await delay(planFixture.offscreenWaitMs);
 const offscreen=await state();
 assert.deepEqual([offscreen.input,offscreen.width,offscreen.height],[beforeScale.input,beforeScale.width,beforeScale.height],"input or CSS viewport changed during the scale update");
 assert.equal(offscreen.detail,0,"an offscreen image requested high-resolution pixels");
 for(const step of plan.reveal)await pan(step,canvas);
 await page.mouse.move(2,2);await page.waitForFunction(()=>globalThis.__drawVisiblePaneGate.detail>0,undefined,{timeout:60000});
 const frozen=await state(),afterBox=await canvas.boundingBox();
 assert(afterBox&&["x","y","width","height"].every(key=>Math.abs(box[key]-afterBox[key])<0.1),"canvas changed size during pan");
 const w=fixture.region.width*fixture.scale/dpr,h=fixture.region.height*fixture.scale/dpr;
 const clip={x:Math.round((box.x+box.width/2)*dpr-fixture.region.width*fixture.scale/2)/dpr,y:Math.round((box.y+box.height/2)*dpr-fixture.region.height*fixture.scale/2)/dpr,width:w,height:h};
 assert(clip.x>=box.x&&clip.y>=box.y&&clip.x+w<=box.x+box.width&&clip.y+h<=box.y+box.height,"capture does not fit the canvas");
 let baseline=null,heldCss,anchors;const baselineDeadline=Date.now()+15000;
 do{const image=await page.screenshot({clip,scale:"device"}),score=await inspectCapture(image,refs);report.frames.push(score);
  if(!score.accepted&&score.fiducialRmse<=fixture.maxFiducialRmse&&score.contrast<fixture.minimumContrast){baseline=score;await writeFile(join(output,"visible-pane-before.png"),image);heldCss=await page.screenshot({clip,scale:"css"});anchors=await displayScaleAnchorsV1(heldCss);break;}await delay(200);
 }while(Date.now()<baselineDeadline);
 assert(baseline,"no centred lower-detail frame while decode was held");
 assert.equal((await state()).input,frozen.input,"unexpected input after the final pan");
 await page.evaluate(()=>globalThis.__drawVisiblePaneGate.release());
 let accepted=null;const deadline=Date.now()+60000;
 do{const image=await page.screenshot({clip,scale:"device"}),score=await inspectCapture(image,refs);report.frames.push(score);
  if(score.accepted&&score.contrast-baseline.contrast>=fixture.minimumContrastGain){accepted=score;await writeFile(join(output,"visible-pane-sharp.png"),image);break;}await delay(250);
 }while(Date.now()<deadline);
 assert(accepted,"visible image did not refine after the final pan");
 const final=await state();assert.deepEqual([final.input,final.dpr,final.width,final.height],[frozen.input,frozen.dpr,frozen.width,frozen.height],"input or viewport changed while detail prepared");
 const shifts=assertDisplayScaleViewV1(anchors,await displayScaleAnchorsV1(await page.screenshot({clip,scale:"css"})));
 const svgExport=await assertDrawSvgImageExport(page,{width:fixture.width,height:fixture.height,pixels:refs.source},join(output,"visible-pane-export.svg"));
 const importContext=await browser.newContext({locale,viewport:{width:1600,height:1000},serviceWorkers:"block"});
 let svgImport;
 try{
  const importPage=await importContext.newPage();
  await openDrawing(importPage,"svg-import");
  await expectLayers(importPage,0);
  svgImport=await assertDrawSvgImportRasterV1(importPage,{
   exportCommand:drawFixture.exportCommand,svg:svgFixture.svg,colourRgb:svgFixture.colourRgb,
   waitForImport:()=>expectLayers(importPage,1),output:join(output,"svg-import.png"),
  });
 }finally{await importContext.close();}
 assert.deepEqual(faults,[]);await receipt();
 Object.assign(report,{passed:true,plan,atStart,visibleCounts,beforeScale,offscreen,offscreenCounts,frozen,final,baseline,accepted,anchorShifts:shifts,svgExport,svgImport});
}catch(error){report.passed=false;report.failure=String(error?.stack??error);throw error;}
finally{await page.evaluate(()=>globalThis.__drawVisiblePaneGate?.release()).catch(()=>{});await writeFile(join(output,"visible-pane-report.json"),JSON.stringify(report,null,2));await context.close();await browser.close();}
