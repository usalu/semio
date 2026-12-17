import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { rasterAxWitness } from "./wgpu-raster-ax-witness-2026-12-09";

const methods=["closeOriginalFrame","closeOriginalFrameContext"] as const;
function instrument(source:string):string {
 for(const method of methods){
  const needle=`const complete = this.#call((turn) => native.${method}(...this.#input(turn)));`;
  assert.equal(source.split(needle).length,2,`exact ${method} site required`);
  const body=`const complete = this.#call((turn) => {const result=native.${method}(...this.#input(turn));const refusal=native.originalFrameReceiptRefusal();const state=globalThis.__wgpuCloseScalar??=( {count:0,tail:[]} );const scalars=Array.from({length:16},(_,i)=>String(native.originalFrameReceiptScalar(i)));const row={phase:"${method}",count:++state.count,result,refusal,scalars};state.tail.push(row);if(state.tail.length>12)state.tail.shift();if(refusal||result)console.log("WGPU_CLOSE_SCALARS",JSON.stringify(state));return result;});`;
  source=source.replace(needle,body);
 }
 return source;
}
const argument=process.argv[2];assert(argument,"pass endpoint URL or --validate <bundle>");
if(argument==="--validate"){
 const path=process.argv[3];assert(path,"pass generated Worker bundle");const changed=instrument(await readFile(path,"utf8"));
 assert.equal((changed.match(/WGPU_CLOSE_SCALARS/g)??[]).length,2);console.log("WGPU_CLOSE_PROBE_VALIDATED");
}else{
 const address=new URL(argument);address.searchParams.set("example","demo");
 const browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
 try{
  const page=await(await browser.newContext({viewport:{width:1600,height:1050},deviceScaleFactor:1,locale:"en-US"})).newPage();
  let installed=false;
  await page.route(url=>decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"),async route=>{const response=await route.fetch(),workerFile=process.env.RASTER_WGPU_FRAME_WORKER_FILE,body=instrument(workerFile?await readFile(workerFile,"utf8"):await response.text());installed=true;await route.fulfill({response,body});});
  page.on("console",m=>{if(m.text().includes("WGPU_CLOSE_SCALARS")||m.text().includes("WGPU_CLOSE_EVENT")||m.text().includes("original guest context close failed"))console.log(m.text());});
  await page.addInitScript(()=>{localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1");const Native=Worker;(window as any).__closeEvents=[];window.Worker=class extends Native{constructor(url:string|URL,options?:WorkerOptions){super(url,options);const frame=decodeURIComponent(String(url)).includes("🎞️frame-worker.js/🟨️.js");this.addEventListener("message",e=>{if(frame&&["closed","fault"].includes(e.data?.kind)){const row={kind:e.data.kind,code:e.data.code,detail:e.data.detail};(window as any).__closeEvents.push(row);console.log("WGPU_CLOSE_EVENT",JSON.stringify(row));}});}};});
  const response=await page.goto(address.toString(),{waitUntil:"domcontentloaded",timeout:120000});assert(response?.ok());
  await page.waitForSelector("[data-semio-os-ready]",{state:"attached",timeout:180000});assert(installed,"frame bundle was not instrumented");console.log("WGPU_CLOSE_BOOT_READY");
  const state=()=>page.evaluate(async()=>{const a=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());return a.windows.flatMap((w:any)=>w.nodes.map((n:any)=>({...n,windowId:w.windowId})));});
  const until=async(test:(v:any[])=>boolean)=>{const end=Date.now()+120000;while(Date.now()<end){const n=await state().catch(()=>[]);if(test(n))return n;await page.waitForTimeout(500);}throw Error("requested projected state unavailable");};
  const documentId=(ns:any[],windowId:string)=>{const rows=ns.filter(n=>n.windowId===windowId),i=rows.findIndex(n=>n.key==="framework.scene.paint2d.documentSync");if(i<0)return null;let text="";for(let j=i+1;j<rows.length&&rows[j].depth>rows[i].depth;j++)if(rows[j].role==="paragraph")text+=rows[j].label??"";return rasterAxWitness(text)?.id??null;};
  const skipSwitch = process.env.RASTER_WGPU_CLOSE_AT_BOOT === "1";
  if (!skipSwitch) {
    await until(ns=>ns.some(n=>n.key==="playground.navbar.fixture"&&n.rect)&&documentId(ns,"raster-composite")=="semio-demo"&&documentId(ns,"raster-navigator")=="semio-demo");
    const press=async(n:any)=>{assert(n?.rect&&n.windowId==="shell.chrome");const [x,y,w,h]=n.rect;await page.mouse.click(x+w/2,y+h/2);};
    console.log("WGPU_CLOSE_DEMO_READY");
    await press((await state()).find(n=>n.key==="playground.navbar.fixture"&&n.rect));
    const options=await until(ns=>ns.some(n=>n.label==="Emblem Study"&&n.actionable));const option=options.find(n=>n.label==="Emblem Study"&&n.actionable);
    if(option.windowId==="shell.chrome"&&option.rect)await press(option);else{await page.getByRole(option.role,{name:option.label,exact:true}).first().focus();await page.keyboard.press("Enter");}
    await until(ns=>ns.some(n=>n.key==="playground.navbar.fixture"&&n.label==="Emblem Study")&&documentId(ns,"raster-composite")=="emblem-study"&&documentId(ns,"raster-navigator")=="emblem-study");
    console.log("WGPU_CLOSE_SWITCH_READY");
  }
  await page.waitForTimeout(3000);await page.evaluate(()=>window.dispatchEvent(new PageTransitionEvent("pagehide")));
  await page.waitForFunction(()=>(window as any).__closeEvents.length>0,null,{timeout:60000});
  const events=await page.evaluate(()=>(window as any).__closeEvents);console.log("WGPU_CLOSE_RESULT",JSON.stringify(events));assert(events.some((event:{kind:string})=>event.kind==="closed"),"WGPU frame worker did not close");
 }finally{await browser.close();}
}
