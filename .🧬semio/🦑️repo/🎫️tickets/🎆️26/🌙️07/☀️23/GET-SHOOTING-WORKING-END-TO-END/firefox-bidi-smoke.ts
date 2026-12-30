import {strict as assert} from "node:assert";
import {writeFile} from "node:fs/promises";
import {join} from "node:path";
import {withStockFirefoxBidiV1} from "./firefox-bidi.ts";
import {importForestV1} from "./firefox-bidi-import.ts";
import {observeBrowserImportsV1} from "./import-observer.ts";

const [url,model,...extra]=process.argv.slice(2);
if(!url||extra.length)throw Error("Usage: firefox-bidi-smoke.ts <loopback-site-url> [forest.glb]");
const target=new URL(url);
if(target.protocol!=="http:"||!["127.0.0.1","localhost","[::1]"].includes(target.hostname))throw Error("Loopback HTTP site required");

await withStockFirefoxBidiV1(async browser=>{
 await browser.command("session.subscribe",{events:["network.beforeRequestSent","log.entryAdded"]});
 if(model)await browser.command("script.addPreloadScript",{functionDeclaration:observeBrowserImportsV1.toString()});
 const tree=await browser.command("browsingContext.getTree",{}),context=tree.contexts[0].context;
 await browser.command("browsingContext.navigate",{context,url:target.href,wait:"interactive"});
 const expression=`(async()=>{
  const image=document.querySelector(".semio-icon-render-host img"),canvas=document.querySelector("canvas");
  const rect=canvas?.getBoundingClientRect();
  const menu=[...document.querySelectorAll('[role="menuitem"]')].some(element=>element.textContent?.trim()==="File");
  const status=await fetch(location.href,{cache:"no-store"}).then(response=>response.status);
  if(image instanceof HTMLImageElement && image.complete && image.naturalWidth>0)await image.decode();
  return JSON.stringify({origin:location.origin,language:navigator.language,menuLabels:[...document.querySelectorAll('[role="menuitem"]')].slice(0,12).map(e=>({text:e.textContent?.trim(),label:e.getAttribute("aria-label")})),status,secure:isSecureContext,width:innerWidth,height:innerHeight,
   menu,ready:document.documentElement.hasAttribute("data-semio-os-ready")&&!document.getElementById("semio-boot"),
   fault:document.documentElement.getAttribute("data-semio-os-error"),
   canvas:!!rect&&rect.width>0&&rect.height>0,
   preview:image instanceof HTMLImageElement&&image.complete&&image.naturalWidth>0&&image.naturalHeight>0,
   previewWidth:image instanceof HTMLImageElement?image.naturalWidth:0,
   previewHeight:image instanceof HTMLImageElement?image.naturalHeight:0});
 })()`;
 const timeout=Number(process.env.FIREFOX_SMOKE_TIMEOUT_MS??120000);if(!Number.isFinite(timeout)||timeout<1000||timeout>120000)throw Error("Invalid smoke timeout");
 const deadline=Date.now()+timeout;let state:any,lastProgress=0;
 while(Date.now()<deadline){
  const result=await browser.command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});
  if(result.type!=="success"||result.result?.type!=="string")throw Error("Firefox startup evaluation failed: "+JSON.stringify(result));
  state=JSON.parse(result.result.value);
  assert.equal(state.fault,null,"Shooting reported a boot fault");
  if(state.menu&&state.ready&&state.canvas&&state.preview)break;
  if(Date.now()-lastProgress>=5000){console.log("Firefox startup: "+JSON.stringify(state));lastProgress=Date.now()}
  await new Promise(resolve=>setTimeout(resolve,300));
 }
 assert(state?.secure,"Loopback must be a secure context");
 assert.equal(state.origin,target.origin,"Unexpected navigation origin");
 assert(state.status>=200&&state.status<300,"Site entry returned an HTTP error");
 assert(state.width>=800&&state.height>=500,"Desktop viewport too small");
 assert(state.menu&&state.ready&&state.canvas&&state.preview,"Shooting desktop or decoded preview did not become ready: "+JSON.stringify(state));
 if(model){
  const skip=await browser.command("script.evaluate",{
   expression:`(()=>{const skip=[...document.querySelectorAll("button")].find(button=>button.textContent?.trim()==="Skip"&&button.getClientRects().length);skip?.click()})()`,
   target:{context},awaitPromise:false,resultOwnership:"none",
  });
  assert.equal(skip.type,"success","Firefox tour check failed");
  await importForestV1(browser,context,model,process.env.SEMIO_FIREFOX_INTERCEPT_PICKER==="1"?"intercept":process.env.SEMIO_FIREFOX_NATIVE_PICKER==="1");
 }
 const errors=browser.events.filter(event=>event.method==="log.entryAdded"&&event.params?.type==="javascript"&&event.params?.level==="error");
 assert.deepEqual(errors,[],"Firefox reported JavaScript errors");
 const outside=new Set(browser.events.filter(event=>event.method==="network.beforeRequestSent").map(event=>event.params?.request?.url).filter((value):value is string=>typeof value==="string").map(value=>new URL(value)).filter(value=>(value.protocol==="http:"||value.protocol==="https:")&&value.origin!==target.origin).map(value=>value.origin));
 assert.deepEqual([...outside],[],"Unexpected external requests");
 const screenshot=await browser.command("browsingContext.captureScreenshot",{context,origin:"viewport"}),bytes=Buffer.from(screenshot.data,"base64");
 assert(bytes.length>100&&bytes.subarray(0,8).equals(Buffer.from([137,80,78,71,13,10,26,10])),"Firefox screenshot is not PNG");
 const file=join(import.meta.dir,"🗑️generated","firefox-bidi-startup.png");await writeFile(file,bytes);
 console.log(JSON.stringify({browser:"stock-firefox-bidi",startup:"pass",preview:"pass",...(model?{forestImport:"pass"}:{}),...state,screenshot:file}));
});
