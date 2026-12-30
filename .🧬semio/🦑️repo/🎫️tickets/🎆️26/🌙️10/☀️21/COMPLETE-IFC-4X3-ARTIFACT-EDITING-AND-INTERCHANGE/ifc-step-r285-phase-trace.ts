/** 🔬 Trace a diagnostic-only worker marker and real page preparation around R285. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
const generated=resolve(import.meta.dirname,"🗑️generated"),base=resolve(generated,"r285-a"),instrumented=resolve(generated,"step-trace-r285-a");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc");
const hash=(v:Uint8Array)=>createHash("sha256").update(v).digest("hex"),input=await readFile(fixture);
assert.equal(hash(input),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
assert.equal((await inspectStandaloneIfcPages(base)).sha256,"62cde729585424d66ede8008134145ffd64983cef24c332525aceac17e77e1b1");
assert.equal((await inspectStandaloneIfcPages(instrumented)).sha256,"9b18aa9113198bb134e4af4c37bc9655f0756f218cf724f8a7fee398b42065e5");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const a=await serveStaticSite(base),b=await serveStaticSite(instrumented),browser=await chromium.launch();
const rows:any[]=[];
try{
 for(const [index,which] of ["exact","marked","marked","exact","exact","marked"].entries()){
  const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true}),server=which==="exact"?a:b;
  try{
   await page.addInitScript(()=>{
    const Native=window.Worker,w=window as any;
    w.__trace={messages:[],gaps:[],longtasks:[]};
    window.Worker=class extends Native{constructor(url:string|URL,options?:WorkerOptions){super(url,options);this.addEventListener("message",({data}:MessageEvent)=>{if(data?.phase==="ifc-audit-pre-post")w.__trace.messages.push({kind:"pre",page:performance.now(),absolute:performance.timeOrigin+performance.now(),workerAbsolute:data.completed});else if(data?.kind==="ifc4x3-preview")w.__trace.messages.push({kind:"terminal",page:performance.now(),absolute:performance.timeOrigin+performance.now()})})}};
    try{new PerformanceObserver(list=>{for(const entry of list.getEntries())w.__trace.longtasks.push({start:entry.startTime,duration:entry.duration,name:entry.name})}).observe({type:"longtask",buffered:true})}catch{}
   });
   await page.goto(server.origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
   const cdp=await page.context().newCDPSession(page),trace=which==="marked"&&index===1;
   let traceResult:Promise<any>|undefined;
   if(trace){traceResult=new Promise(resolve=>cdp.once("Tracing.tracingComplete",resolve));await cdp.send("Tracing.start",{categories:"devtools.timeline,v8,blink.user_timing",transferMode:"ReturnAsStream"})}
   await page.evaluate(()=>{
    const w=window as any;performance.mark("ifc-audit-trace-origin");w.__trace.start=performance.now();
    let last=0;const tick=(now:number)=>{if(last&&now-last>20)w.__trace.gaps.push({start:last,end:now,duration:now-last});last=now;w.__trace.raf=requestAnimationFrame(tick)};w.__trace.raf=requestAnimationFrame(tick);
   });
   const started=performance.now();await page.locator("#file").setInputFiles(fixture);
   await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.startsWith("Ready"),null,{timeout:45000});
   await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!(document.querySelector("#download-preview") as HTMLButtonElement)?.disabled,null,{timeout:45000});
   await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
   const elapsed=performance.now()-started;
   const pageData=await page.evaluate(()=>{
    const w=window as any;cancelAnimationFrame(w.__trace.raf);
    return {...w.__trace,marks:performance.getEntriesByType("mark").filter(e=>e.name.startsWith("ifc-audit")).map(e=>({name:e.name,start:e.startTime}))};
   });
   const image=await page.locator("#view").evaluate(async(canvas:HTMLCanvasElement)=>{const rgba=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",rgba)),v=>v.toString(16).padStart(2,"0")).join("")});
   const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);assert.deepEqual(await readFile(await download.path()),input);
   let traceInfo:any;
   if(trace&&traceResult){
    await cdp.send("Tracing.end");const completed=await traceResult;let chunks="",eof=false;
    while(!eof){const part=await cdp.send("IO.read",{handle:completed.stream});chunks+=part.data;eof=part.eof}
    await cdp.send("IO.close",{handle:completed.stream});
    await writeFile(resolve(generated,"ifc-step-r285-phase-trace.json"),chunks);
    const events=JSON.parse(chunks).traceEvents as any[];
    const renderer=new Set(events.filter(e=>e.ph==="M"&&e.name==="thread_name"&&e.args?.name==="CrRendererMain").map(e=>e.pid+":"+e.tid));
    const mark=events.find(e=>e.name==="ifc-audit-trace-origin"&&renderer.has(e.pid+":"+e.tid));
    const offset=mark?mark.ts/1000-(pageData.marks.find((m:any)=>m.name==="ifc-audit-trace-origin")?.start??0):undefined;
    const gaps=pageData.gaps.filter((g:any)=>g.duration>25);
    traceInfo={bytes:Buffer.byteLength(chunks),originFound:!!mark,rendererThreads:renderer.size,gapEvents:gaps.map((gap:any)=>({
      ...gap,events:offset===undefined?[]:events.filter(e=>renderer.has(e.pid+":"+e.tid)&&e.ph==="X"&&e.dur>=1000&&e.ts/1000<offset+gap.end&&(e.ts+e.dur)/1000>offset+gap.start).sort((x,y)=>y.dur-x.dur).slice(0,8).map(e=>({name:e.name,duration:e.dur/1000,offset:e.ts/1000-offset}))
    }))};
   }
   rows.push({which,elapsed,image,...pageData,traceInfo});console.log(JSON.stringify(rows.at(-1)));
  }finally{await page.close()}
 }
 assert.equal(new Set(rows.map(row=>row.image)).size,1,"terrain pixels differ");
 console.log(JSON.stringify({browser:browser.version(),fixtureSha256:hash(input),rows:rows.length}));
}finally{await browser.close();await closeStaticSite(a.server);await closeStaticSite(b.server)}
