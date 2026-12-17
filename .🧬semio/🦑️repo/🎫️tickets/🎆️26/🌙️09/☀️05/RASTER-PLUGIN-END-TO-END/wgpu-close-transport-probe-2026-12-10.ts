import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { rasterAxWitness } from "./wgpu-raster-ax-witness-2026-12-09";

const methods=["closeOriginalFrame","closeOriginalFrameContext"] as const;
const censusAfter = Number(process.env.RASTER_WGPU_CLOSE_CENSUS_AFTER ?? "0");
const turnDiagnostics = process.env.RASTER_WGPU_CLOSE_TURN_DIAGNOSTICS === "1";
const gateDiagnostics = process.env.RASTER_WGPU_CLOSE_GATE_DIAGNOSTICS === "1";
assert(Number.isSafeInteger(censusAfter) && censusAfter >= 0, "Invalid close census turn");
function instrument(source:string):string {
 for(const method of methods){
  const needle=`const complete = this.#call((turn) => native.${method}(...this.#input(turn)));`;
  assert.equal(source.split(needle).length,2,`exact ${method} site required`);
  const before=turnDiagnostics?`const diagnostic=globalThis.__wgpuCloseTurnDiagnostic??=( {phase5:false,reported:false} );if(!diagnostic.installed){diagnostic.installed=true;const original=console.debug.bind(console);console.debug=(...args)=>{if(args.some(value=>typeof value==="string"&&value.includes("original frame close phase=5")))diagnostic.phase5=true;original(...args)};}`:"";
  const sample=turnDiagnostics?`if((state.count&(state.count-1))===0||(diagnostic.phase5&&!diagnostic.reported)){const firstPhase5=diagnostic.phase5&&!diagnostic.reported;if(firstPhase5)diagnostic.reported=true;let clockUs=null;try{const clock=globalThis.semioOriginalFrameClockUs;if(typeof clock==="function")clockUs=String(clock())}catch{}console.log("WGPU_CLOSE_TURN",JSON.stringify({phase:"${method}",count:state.count,firstPhase5,operation:String(turn.input.operation),generation:String(turn.input.generation),epoch:String(turn.input.epoch),grant:turn.input.grant,fuel:String(turn.fuel),budgetFuel:String(turn.budgetFuel),deadlineUs:String(turn.deadlineUs),cancelled:turn.cancelled,clockUs}));}`:"";
  const body=`const complete = this.#call((turn) => {${before}const result=native.${method}(...this.#input(turn));const refusal=native.originalFrameReceiptRefusal();const state=globalThis.__wgpuCloseScalar??=( {count:0,tail:[]} );const scalars=Array.from({length:16},(_,i)=>String(native.originalFrameReceiptScalar(i)));const row={phase:"${method}",count:++state.count,result,refusal,scalars};state.tail.push(row);if(state.tail.length>12)state.tail.shift();if(refusal||result)console.log("WGPU_CLOSE_SCALARS",JSON.stringify(state));if((state.count&(state.count-1))===0)console.log("WGPU_CLOSE_PROGRESS",JSON.stringify(row));${sample}if(state.count===${method==="closeOriginalFrameContext"?censusAfter:0}&&!result&&!refusal){console.log("WGPU_CLOSE_DIAGNOSTIC_STALE_EPOCH",state.count);native.${method}(...this.#input(turn));}return result;});`;
  source=source.replace(needle,body);
 }
 if(gateDiagnostics){
  const original="await this.owner.returnClosed(this.admission, true);";
  assert.equal(source.split(original).length,2,"exact returnClosed site required");
  source=source.replace(original,`console.log("WGPU_CLOSE_GATE", "before-return-closed");${original}console.log("WGPU_CLOSE_GATE", "after-return-closed");`);
  const start="await originalFrameSource?.close();";
  assert.equal(source.split(start).length,2,"exact frame source close site required");
  source=source.replace(start,`${start}console.log("WGPU_CLOSE_GATE", "frame-source-closed");let __closeGateTurns=0;`);
  const check="if (runtimeCloseComplete && jobsCloseComplete && (frameTurns?.terminalIsEmpty() ?? true))";
  assert.equal(source.split(check).length,2,"exact close gate required");
  source=source.replace(check,`if (((++__closeGateTurns)&(__closeGateTurns-1))===0)console.log("WGPU_CLOSE_GATE",JSON.stringify({turn:__closeGateTurns,runtimeCloseComplete,jobsCloseComplete,frameTerminal:frameTurns?.terminalIsEmpty()??true,closeOwner:closeOwner2}));${check}`);
 }
 return source;
}
const argument=process.argv[2];assert(argument,"pass endpoint URL or --validate <bundle>");
if(argument==="--validate"){
 const path=process.argv[3];assert(path,"pass generated Worker bundle");const changed=instrument(await readFile(path,"utf8"));
 assert.equal((changed.match(/WGPU_CLOSE_SCALARS/g)??[]).length,2);new Bun.Transpiler({loader:"js"}).transformSync(changed);console.log("WGPU_CLOSE_PROBE_VALIDATED");
}else{
 const address=new URL(argument);address.searchParams.set("example","demo");
 const browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
 try{
  const page=await(await browser.newContext({viewport:{width:1600,height:1050},deviceScaleFactor:1,locale:"en-US"})).newPage();
  let installed=false, viewerStalled=false;
  await page.context().route(url=>decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"),async route=>{const response=await route.fetch(),workerFile=process.env.RASTER_WGPU_FRAME_WORKER_FILE,body=instrument(workerFile?await readFile(workerFile,"utf8"):await response.text());installed=true;await route.fulfill({response,body});});
  page.on("console",m=>{const text=m.text();if(/chrome close sample phase=CloseDocument opportunities=64 .*external_close=true external_terminal=false/.test(text)){viewerStalled=true;console.log("WGPU_CLOSE_VIEWER_STALL",text);}if(m.type()==="error"||/WGPU_CLOSE_|original frame close|original guest context close failed|browser component close/.test(text))console.log("WGPU_CONSOLE",m.type(),text);});
  page.on("pageerror",e=>console.log("WGPU_PAGE_ERROR",String(e)));
  page.on("worker",worker=>{console.log("WGPU_WORKER_CREATED",worker.url());worker.on("close",()=>console.log("WGPU_WORKER_CLOSED",worker.url()));});
  await page.addInitScript(()=>{
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1");
    const state:any={url:location.href,workers:[],listeners:0,events:[],pagehide:0};(window as any).__wgpuCloseProbe=state;
    const add=window.addEventListener.bind(window),remove=window.removeEventListener.bind(window),listeners=new Set<any>();
    window.addEventListener=((type:any,listener:any,options:any)=>{if(type==="pagehide"&&listener){listeners.add(listener);state.listeners=listeners.size;console.log("WGPU_CLOSE_LISTENER",state.listeners);}return add(type,listener,options);}) as typeof window.addEventListener;
    window.removeEventListener=((type:any,listener:any,options:any)=>{if(type==="pagehide"){listeners.delete(listener);state.listeners=listeners.size;}return remove(type,listener,options);}) as typeof window.removeEventListener;
    add("pagehide",()=>{state.pagehide++;console.log("WGPU_CLOSE_PAGEHIDE",JSON.stringify({url:location.href,listeners:state.listeners,workers:state.workers}));},true);
    const Native=Worker;
    window.Worker=class extends Native{
      record:any;
      constructor(url:string|URL,options?:WorkerOptions){super(url,options);const record:any={url:String(url),sent:{},received:{},errors:[]};this.record=record;state.workers.push(record);console.log("WGPU_CLOSE_WORKER",JSON.stringify({url:record.url}));
        this.addEventListener("message",e=>{const d=e.data,k=d?.kind??"unknown";record.received[k]=(record.received[k]??0)+1;if(k==="original-stock-request"&&this.record.sent.close){const command=String(d.command);const commands=record.closeStock??=( {} );const count=commands[command]=(commands[command]??0)+1;if((count&(count-1))===0)console.log("WGPU_CLOSE_STOCK",JSON.stringify({command,count}));}if(["closed","fault"].includes(k)){const row={url:record.url,kind:k,code:d.code,detail:d.detail};state.events.push(row);console.log("WGPU_CLOSE_EVENT",JSON.stringify(row));}});
        this.addEventListener("error",e=>{const error={message:e.message,filename:e.filename,line:e.lineno};record.errors.push(error);console.log("WGPU_CLOSE_WORKER_ERROR",JSON.stringify(error));});
      }
      postMessage(message:any,transfer?:any){const k=message?.kind??"unknown";this.record.sent[k]=(this.record.sent[k]??0)+1;if(k==="close")console.log("WGPU_CLOSE_POST",JSON.stringify({url:this.record.url,kind:k}));return transfer===undefined?super.postMessage(message):super.postMessage(message,transfer);}
    };
  });
  const response=await page.goto(address.toString(),{waitUntil:"domcontentloaded",timeout:120000});assert(response?.ok());
  await page.waitForSelector("[data-semio-os-ready]",{state:"attached",timeout:180000});assert(installed,"frame bundle was not instrumented");console.log("WGPU_CLOSE_BOOT_READY");
  const state=()=>page.evaluate(async()=>{const a=JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility());return a.windows.flatMap((w:any)=>w.nodes.map((n:any)=>({...n,windowId:w.windowId})));});
  const until=async(test:(v:any[])=>boolean)=>{const end=Date.now()+120000;while(Date.now()<end){const n=await state().catch(()=>[]);if(test(n))return n;await page.waitForTimeout(500);}throw Error("requested projected state unavailable");};
  const documentId=(ns:any[],windowId:string)=>{const rows=ns.filter(n=>n.windowId===windowId),i=rows.findIndex(n=>n.key==="framework.scene.paint2d.documentSync");if(i<0)return null;let text="";for(let j=i+1;j<rows.length&&rows[j].depth>rows[i].depth;j++)if(rows[j].role==="paragraph")text+=rows[j].label??"";return rasterAxWitness(text)?.id??null;};
  const skipSwitch = process.env.RASTER_WGPU_CLOSE_AT_BOOT === "1";
   if (!skipSwitch || process.env.RASTER_WGPU_CLOSE_WAIT_FOR_DEMO === "1") {
    await until(ns=>ns.some(n=>n.key==="playground.navbar.fixture"&&n.rect)&&documentId(ns,"raster-composite")=="semio-demo"&&documentId(ns,"raster-navigator")=="semio-demo");
    console.log("WGPU_CLOSE_DEMO_READY");
   }
   if (!skipSwitch && process.env.RASTER_WGPU_CLOSE_AFTER_VIEWER_STALL === "1") {
    const viewer=(await until(ns=>ns.some(n=>n.key==="playground.navbar.roles.viewer"&&n.rect))).find(n=>n.key==="playground.navbar.roles.viewer"&&n.rect);
    assert(viewer?.rect&&viewer.windowId==="shell.chrome");const [x,y,w,h]=viewer.rect;await page.mouse.click(x+w/2,y+h/2);
    const end=Date.now()+120000;while(!viewerStalled&&Date.now()<end)await page.waitForTimeout(100);
    assert(viewerStalled,"Viewer close did not reach the nonterminal external token witness");
    console.log("WGPU_CLOSE_SWITCH_READY");
   } else if (!skipSwitch) {
    const press=async(n:any)=>{assert(n?.rect&&n.windowId==="shell.chrome");const [x,y,w,h]=n.rect;await page.mouse.click(x+w/2,y+h/2);};
    await press((await state()).find(n=>n.key==="playground.navbar.fixture"&&n.rect));
    const options=await until(ns=>ns.some(n=>n.label==="Emblem Study"&&n.actionable));const option=options.find(n=>n.label==="Emblem Study"&&n.actionable);
    if(option.windowId==="shell.chrome"&&option.rect)await press(option);else{await page.getByRole(option.role,{name:option.label,exact:true}).first().focus();await page.keyboard.press("Enter");}
    await until(ns=>ns.some(n=>n.key==="playground.navbar.fixture"&&n.label==="Emblem Study")&&documentId(ns,"raster-composite")=="emblem-study"&&documentId(ns,"raster-navigator")=="emblem-study");
    console.log("WGPU_CLOSE_SWITCH_READY");
  }
  if (process.env.RASTER_WGPU_CLOSE_AFTER_SURFACE_DISMISS === "1") {
   const chrome = () => page.evaluate(async () => JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()));
   for (const id of ["raster-navigator", "raster-composite"]) {
    await until(nodes => nodes.some(node => node.windowId === id));
    const hit = (await chrome()).hits.find((candidate: any) => candidate.controlId?.endsWith("." + id + ".close"));
    assert(hit?.rect, "No physical close control for " + id);
    const [x, y, width, height] = hit.rect;
    await page.mouse.click(x + width / 2, y + height / 2);
    await until(nodes => !nodes.some(node => node.windowId === id));
    console.log("WGPU_CLOSE_DISMISSED", id);
   }
   const remaining = (await chrome()).surfaces.map((surface: { id: string }) => surface.id);
   console.log("WGPU_CLOSE_SURFACES", JSON.stringify(remaining));
   assert(!remaining.includes("raster-composite") && !remaining.includes("raster-navigator"));
  }
  const snapshots=async()=>Promise.all(page.frames().map(async frame=>({url:frame.url(),state:await frame.evaluate(()=>(window as any).__wgpuCloseProbe).catch(()=>null)})));
  const deadline=Date.now()+60000;let owner:any;
  while(Date.now()<deadline){const frames=page.frames();for(const frame of frames){const state=await frame.evaluate(()=>(window as any).__wgpuCloseProbe).catch(()=>null);if(state?.listeners>0&&state.workers.some((w:any)=>decodeURIComponent(w.url).includes("🎞️frame-worker.js/🟨️.js"))){owner=frame;break;}}if(owner)break;await page.waitForTimeout(500);}
  console.log("WGPU_CLOSE_BEFORE",JSON.stringify(await snapshots()));assert(owner,"no frame owns both pagehide listener and frame worker");
  await owner.evaluate(()=>window.dispatchEvent(new PageTransitionEvent("pagehide")));
  try{await owner.waitForFunction(()=>(window as any).__wgpuCloseProbe.events.length>0,null,{timeout:Number(process.env.RASTER_WGPU_CLOSE_TIMEOUT_MS??60000)});}finally{console.log("WGPU_CLOSE_AFTER",JSON.stringify(await snapshots()));}
  const events=await owner.evaluate(()=>(window as any).__wgpuCloseProbe.events);console.log("WGPU_CLOSE_RESULT",JSON.stringify(events));assert(events.some((event:{kind:string})=>event.kind==="closed"),"WGPU frame worker did not close");
 }finally{await browser.close();}
}
