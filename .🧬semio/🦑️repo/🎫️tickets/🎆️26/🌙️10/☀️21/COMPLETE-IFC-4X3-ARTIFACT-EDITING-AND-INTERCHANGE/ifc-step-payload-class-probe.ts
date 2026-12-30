/** 🔬 Compare actual worker payload classes; this is not a shipping protocol. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
const generated=resolve(import.meta.dirname,"🗑️generated"),directory=resolve(generated,"step-payload-r285-a");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc"),bytes=await readFile(fixture);
assert.equal(createHash("sha256").update(bytes).digest("hex"),"378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,"21b2cd9d367fb99fac0d0432f9ec6f9cf3aa85438c25605b9eb7c4448eae98a8");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch(),rows:any[]=[];
try{
 for(const mode of ["combined","split","split","combined","combined","split"]){
  const page=await browser.newPage({viewport:{width:1280,height:900}});
  try{
   await page.goto(origin);
   const result=await page.evaluate(async({source,mode})=>{
    const worker=new Worker(new URL("./edition-worker.js?v="+document.documentElement.dataset.ifcWorkerVersion,location.href),{type:"module"});
    let ready=false,snapshot:any,geometry:any,started=0,raf=0,last=0;
    const gaps:{start:number;end:number;duration:number}[]=[],events:any[]=[];
    const stats=(root:any)=>{const stack=[root],seen=new WeakSet<object>();let arrays=0,objects=0,scalars=0,maxArray=0,edges=0;while(stack.length){const value=stack.pop();if(value===null||typeof value!=="object"){scalars++;continue}if(seen.has(value))continue;seen.add(value);if(Array.isArray(value)){arrays++;maxArray=Math.max(maxArray,value.length)}else objects++;for(const child of Object.values(value)){edges++;stack.push(child)}}return{arrays,objects,scalars,maxArray,edges}};
    const digest=async(value:any)=>{const s=JSON.stringify(value,(_key,v)=>typeof v==="bigint"?{__bigint:v.toString()}:typeof v==="number"&&Object.is(v,-0)?{__negativeZero:true}:v);const b=new TextEncoder().encode(s);return{bytes:b.length,sha:Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b)),x=>x.toString(16).padStart(2,"0")).join("")}};
    try{
     await new Promise<void>((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error("worker timeout")),45000);
      worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message))};
      worker.onmessage=event=>{
       const enter=performance.now(),data=event.data,decoded=performance.now();
       if(data.kind==="detect-ready"&&!ready){
        ready=true;started=performance.now();
        const tick=(now:number)=>{if(last&&now-last>20)gaps.push({start:last-started,end:now-started,duration:now-last});last=now;raf=requestAnimationFrame(tick)};raf=requestAnimationFrame(tick);
        worker.postMessage({kind:"ifc4x3-preview",source,auditMode:mode});return;
       }
       if(data.kind==="audit-pre"){events.push({kind:"pre",part:data.part,at:decoded-started,workerAbsolute:data.absolute,pageAbsolute:performance.timeOrigin+decoded});return}
       if(data.kind==="audit-sent"){events.push({kind:"sent",part:data.part,at:decoded-started,workerPostMs:data.ms});return}
       if(data.kind==="audit-snapshot"){snapshot=data.snapshot;events.push({kind:"payload",part:"snapshot",entry:enter-started,at:decoded-started,readMs:decoded-enter});return}
       if(data.kind==="audit-geometry"){geometry=data.geometry;events.push({kind:"payload",part:"geometry",entry:enter-started,at:decoded-started,readMs:decoded-enter});return}
       if(data.kind==="ifc4x3-preview"){snapshot=data.snapshot;geometry=data.geometry;events.push({kind:"payload",part:"combined",entry:enter-started,at:decoded-started,readMs:decoded-enter});return}
       if(data.kind==="audit-done"){clearTimeout(timer);requestAnimationFrame(()=>requestAnimationFrame(()=>{cancelAnimationFrame(raf);resolve()}));return}
       if(data.kind==="ifc4x3-error"||data.kind==="error"){clearTimeout(timer);reject(Error(data.message))}
      };
      worker.postMessage({kind:"detect-ready"});
     });
     worker.terminate();
     const snapshotStats=stats(snapshot),geometryStats=stats(geometry),snapshotDigest=await digest(snapshot),geometryDigest=await digest(geometry);
     return{mode,events,gaps,snapshotStats,geometryStats,snapshotDigest,geometryDigest};
    }finally{cancelAnimationFrame(raf);worker.terminate()}
   },{source:bytes.toString("utf8"),mode});
   rows.push(result);console.log(JSON.stringify(result));
  }finally{await page.close()}
 }
 assert.equal(new Set(rows.map(r=>r.snapshotDigest.sha)).size,1,"snapshot differs");
 assert.equal(new Set(rows.map(r=>r.geometryDigest.sha)).size,1,"geometry differs");
 console.log(JSON.stringify({browser:browser.version(),fixtureSha256:createHash("sha256").update(bytes).digest("hex"),runs:rows.length}));
}finally{await browser.close();await closeStaticSite(server)}
