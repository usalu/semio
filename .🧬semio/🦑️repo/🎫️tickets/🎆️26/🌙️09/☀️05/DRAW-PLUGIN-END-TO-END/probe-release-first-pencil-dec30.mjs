/** ⏱️ Measures a pinned release's visible editor and first projected pencil layer in one fresh browser context. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { preflightPagesPinV1, verifyPagesBootPinV1 } from "./pages-smoke-pin-dec30.mjs";
import { firstPencilMetricsV1, firstPencilDocumentV1, firstPencilGestureV1, firstPencilStylesV1 } from "./first-pencil-phases-dec30.mjs";

const args=process.argv.slice(2),flag=(name,fallback)=>{const index=args.indexOf(name);if(index<0)return fallback;assert(args[index+1]&&!args[index+1].startsWith("--"),name+" needs a value");return args[index+1];};
const origin=flag("--serve"),locale=flag("--locale"),version=flag("--release-version"),outputArg=flag("--output"),engine=flag("--browser","chromium");
assert(origin&&["en","de"].includes(locale)&&/^[a-f0-9]{64}$/u.test(version??"")&&outputArg&&["chromium","webkit","firefox"].includes(engine),"Expected --serve, --locale en|de, --release-version SHA-256, --output and optional --browser");
const ticket=dirname(fileURLToPath(import.meta.url)),generated=resolve(ticket,"🗑️generated"),output=resolve(outputArg),local=relative(generated,output);
assert(local&&!isAbsolute(local)&&local!==".."&&!local.startsWith(".."+sep),"Output must be a fresh directory within the ticket's generated folder");
await mkdir(output,{recursive:false});
const report={origin,locale,releaseVersion:version,engine,phases:[],failures:[],resources:[],status:"running"};
const save=()=>writeFile(join(output,"first-pencil.json"),JSON.stringify(report,null,2)+"\n");
let phase="preflight",start;
const note=(name,detail={})=>{phase=name;const row={name,...start===undefined?{}:{elapsedMs:Math.round(performance.now()-start)},...detail};report.phases.push(row);console.log("[draw-performance] "+JSON.stringify(row));};
let browser;
try {
 note("preflight");await save();
 const pin=await preflightPagesPinV1(origin,version);report.release=pin;
 const fixture=JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json",import.meta.url),"utf8"));
 const shared=JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔣️.json",import.meta.url),"utf8"));
 const tests=resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser"),require=createRequire(join(tests,"🟦️.mjs"));
 const {repoCacheDirectory}=require(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts"));
 process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
 const playwright=require("playwright");
 browser=await playwright[engine].launch({headless:true,...engine==="chromium"?{args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--enable-unsafe-webgpu"]}:{}});
 report.browserVersion=browser.version();
 const context=await browser.newContext({locale,viewport:{width:1600,height:1000},deviceScaleFactor:1}),page=await context.newPage();
 report.device={input:"mouse",isMobile:false,hasTouch:false,requestedViewport:{width:1600,height:1000},requestedDeviceScaleFactor:1,headless:true,gpu:engine==="chromium"?"software WebGPU requested":"browser default"};
 let navigations=0;page.on("framenavigated",frame=>{if(frame===page.mainFrame())navigations++;});page.on("crash",()=>report.failures.push({phase,error:"Page crashed"}));page.on("close",()=>report.failures.push({phase,error:"Page closed"}));
 const target=new URL(origin);target.searchParams.set("plugin","draw");const manifestUrl=new URL("semio-release.json",target).href;
 const stylesheetRequests=[],stylesheetByRequest=new WeakMap();let stylesheetOverflow=false;
 page.on("request",request=>{const url=request.url(),resourceType=request.resourceType();if(resourceType!=="stylesheet"&&!/\.css$/iu.test(new URL(url).pathname))return;if(stylesheetRequests.length>=2048){stylesheetOverflow=true;return;}const row={url,resourceType,status:null,fromServiceWorker:null};stylesheetRequests.push(row);stylesheetByRequest.set(request,row);});
 const resource=(type,url,extra={})=>{if(report.resources.length<500)report.resources.push({phase,type,url,elapsedMs:start===undefined?null:Math.round(performance.now()-start),...extra});};
 page.on("requestfailed",request=>resource("failed",request.url(),{error:request.failure()?.errorText??""}));
 page.on("response",response=>{const row=stylesheetByRequest.get(response.request());if(row){row.status=response.status();row.fromServiceWorker=response.fromServiceWorker();}if(response.status()>=400)resource("http-error",response.url(),{status:response.status()});});
 page.on("pageerror",error=>report.failures.push({phase,error:String(error)}));
 page.on("console",message=>{if(message.type()==="error"||message.text().includes("refused: dispatch-failed")){const location=message.location();report.failures.push({phase,error:message.text(),url:location.url||null});}});
 await page.routeWebSocket(address=>address.host===target.host&&address.searchParams.has("token"),()=>undefined);
 await page.addInitScript(()=>{
  if(window!==window.top)return;
  let timingBufferFull=false;performance.setResourceTimingBufferSize(10000);performance.addEventListener("resourcetimingbufferfull",()=>{timingBufferFull=true;});
  const sample={timeOrigin:performance.timeOrigin,visibleEditorMs:null,osReadyMs:null,style:null};window.__drawFirstPencil=sample;
  const tick=()=>{
   const canvas=document.querySelector('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas');
   if(sample.visibleEditorMs===null&&canvas){const box=canvas.getBoundingClientRect(),style=getComputedStyle(canvas);if(box.width>0&&box.height>0&&style.display!=="none"&&style.visibility!=="hidden"&&canvas.getClientRects().length){
    sample.visibleEditorMs=performance.now();const surface=canvas.closest('[data-drawing-surface]'),surfaceStyle=surface?getComputedStyle(surface):null;
    sample.style={position:surfaceStyle?.position??null,containerType:surfaceStyle?.getPropertyValue("container-type")??null,activeSheets:Array.from(document.styleSheets).filter(sheet=>!sheet.disabled&&(!sheet.media.mediaText||matchMedia(sheet.media.mediaText).matches)).length,timingBufferFull,completedStylesheets:performance.getEntriesByType("resource").filter(entry=>/\.css$/iu.test(new URL(entry.name).pathname)).map(entry=>({name:entry.name,startTime:entry.startTime,duration:entry.duration,transferSize:entry.transferSize}))};
   }}
   if(sample.osReadyMs===null&&document.documentElement?.dataset.semioOsReady)sample.osReadyMs=performance.now();
   if(sample.visibleEditorMs===null||sample.osReadyMs===null)requestAnimationFrame(tick);
  };requestAnimationFrame(tick);
 });
 start=performance.now();note("navigate");
 const [boot,navigation]=await Promise.all([page.waitForResponse(response=>response.url()===manifestUrl&&response.request().frame()===page.mainFrame(),{timeout:180000}),page.goto(target.href,{waitUntil:"domcontentloaded",timeout:180000})]);
 assert.equal(navigation?.status(),200);await verifyPagesBootPinV1(boot,target,pin,"boot");note("boot-manifest",{entry:pin.entry});await save();
 await page.waitForFunction(()=>document.documentElement.dataset.semioOsReady||document.documentElement.dataset.semioOsError,undefined,{timeout:180000});
 assert.equal(await page.evaluate(()=>document.documentElement.dataset.semioOsReady),shared.ready);
 const canvas=page.locator('[data-surface-role="editor"]:visible [data-ui-node-key="drawing.play.composite"] canvas:visible').first();
 await canvas.waitFor({state:"visible",timeout:90000});
 await page.waitForFunction(()=>window.__drawFirstPencil?.visibleEditorMs!=null&&window.__drawFirstPencil?.osReadyMs!=null,undefined,{timeout:15000});
 report.browserClock=await page.evaluate(()=>window.__drawFirstPencil);
 report.stylesheet=firstPencilStylesV1(report.browserClock.style,stylesheetRequests.map(row=>({...row})),stylesheetOverflow);
 report.environment=await page.evaluate(()=>({language:document.documentElement.lang,viewport:{width:innerWidth,height:innerHeight},devicePixelRatio,screen:{width:screen.width,height:screen.height},userAgent:navigator.userAgent,platform:navigator.platform,hardwareConcurrency:navigator.hardwareConcurrency,maxTouchPoints:navigator.maxTouchPoints}));
 assert.deepEqual(report.environment.viewport,report.device.requestedViewport,"Requested viewport differs from browser viewport");
 assert.equal(report.environment.language,locale,"The requested locale must be active");
 note("editor-visible",{browserNavigationMs:report.browserClock.visibleEditorMs});await save();
 const status=page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
 if(!await status.isVisible())await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click({timeout:15000});
 const layers=expected=>page.waitForFunction(n=>{const m=document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent?.match(/(\d+) (?:layers?|Ebenen?)/);return m&&Number(m[1])===n;},expected,{timeout:90000});
 await layers(0);
 await page.waitForFunction(()=>{const surface=document.querySelector('[data-surface-role="editor"] [data-drawing-surface]');if(!surface||surface.closest("[inert]"))return false;surface.focus({preventScroll:true});return document.activeElement===surface;},undefined,{timeout:15000});
 await page.keyboard.press("b");
 await page.waitForFunction(()=>document.querySelector('[data-surface-role="editor"] [data-drawing-surface]')?.getAttribute("data-canvas-keyboard-utility")==="pencil",undefined,{timeout:30000});
 note("pencil-ready");await save();
 const box=await canvas.boundingBox();assert(box&&box.width>0&&box.height>0);const points=fixture.pencil.map(([x,y])=>[box.x+x*box.width,box.y+y*box.height]);
 await firstPencilGestureV1({move:(point,steps)=>page.mouse.move(...point,steps?{steps}:undefined),down:()=>page.mouse.down(),up:()=>page.mouse.up(),layers,note:async name=>{note(name);}},points);
 await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>resolve())));note("frame-after-publication");
 const documentEnd=await page.evaluate(()=>({endTimeOrigin:performance.timeOrigin,visibilityState:document.visibilityState,navigationType:performance.getEntriesByType("navigation")[0]?.type}));
 report.document={navigations,timeOrigin:report.browserClock.timeOrigin,...documentEnd,viewport:report.environment.viewport,devicePixelRatio:report.environment.devicePixelRatio};firstPencilDocumentV1(report.document);
 report.metrics=firstPencilMetricsV1(report.phases,report.browserClock);
 assert.equal(report.failures.length,0,JSON.stringify(report.failures));report.status="passed";
} catch(error){report.status="failed";report.failure={phase,message:String(error),...(error.cause?{cause:String(error.cause)}:{})};console.error("[draw-performance] "+JSON.stringify(report.failure));process.exitCode=1;}
finally {await save();await browser?.close().catch(()=>undefined);}
