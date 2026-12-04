import { chromium } from "playwright";
const browser=await chromium.launch({headless:true,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
const page=await (await browser.newContext({viewport:{width:1600,height:1050},locale:"en-US"})).newPage();
await page.addInitScript(()=>{
 try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1"); } catch {}
 const Native=Worker;
 (window as any).__workerEvents=[]; (window as any).__stockGroups={}; (window as any).__frameGroups={};
 window.Worker=class extends Native{
  constructor(url:string|URL,options?:WorkerOptions){
   super(url,options);
   const events=(window as any).__workerEvents, owner=(options?.name??String(url).split("?")[0].slice(-300));
   this.addEventListener("message",event=>{const m=event.data;const kind=String(m?.kind??"unknown");if(kind==="original-stock-request"){const group=owner+"|"+String(m.command??"unknown");const map=(window as any).__stockGroups;map[group]=(map[group]??0)+1;}if(kind==="frame"){const group=String(m.generation??"unknown")+"|"+String(m.workerStepVerdict??"unknown");const map=(window as any).__frameGroups;map[group]=(map[group]??0)+1;}const found=events.find((v:any)=>v.kind===kind);if(found){found.count++;if(kind==="frame")found.last={progress:m.progress,verdict:m.workerStepVerdict,requestFrame:m.requestFrame,faultCode:m.faultCode,workerDurationMs:m.workerDurationMs};}else events.push({kind,count:1,detail:m?.detail??null,requestId:m?.requestId??null,last:kind==="frame"?{progress:m.progress,verdict:m.workerStepVerdict,requestFrame:m.requestFrame,faultCode:m.faultCode,workerDurationMs:m.workerDurationMs}:undefined});});
   this.addEventListener("error",event=>events.push({kind:"error",message:event.message}));
  }
 };
});
const logs:string[]=[];page.on("pageerror",error=>logs.push("pageerror "+error.message));page.on("console",message=>{if(logs.length<500&&(["error","warning"].includes(message.type())||message.text().includes("[TRACE]")))logs.push(message.type()+" "+message.text().slice(0,500));});
try{
 const response=await page.goto("http://127.0.0.1:6160/?plugin=raster",{waitUntil:"domcontentloaded"});await page.waitForTimeout(5000);
 const state=await page.evaluate(async()=>{const h=(window as any).semioWgpuIntrospection;const call=async(name:string)=>h?JSON.parse(await h[name]()):null;return {ready:document.documentElement.getAttribute("data-semio-os-ready"),error:document.documentElement.getAttribute("data-semio-os-error"),body:document.body.innerText.slice(0,4000),events:(window as any).__workerEvents,stockGroups:(window as any).__stockGroups,frameGroups:(window as any).__frameGroups,chrome:await call("dumpChrome"),frame:await call("dumpFrameStats"),canvases:[...document.querySelectorAll("canvas")].map(c=>({width:c.width,height:c.height,html:c.outerHTML.slice(0,400)})),gpu:!!navigator.gpu};});
 console.log(JSON.stringify({http:response?.status(),state,logs},null,2));
}finally{await browser.close();}
