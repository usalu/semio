/** ⏱️ Measures the pinned IFC worker and preview through a virtual browser response overlay. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve,basename} from "node:path";
import {pathToFileURL} from "node:url";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {chromium} from "playwright";

const root=resolve(import.meta.dirname,"🗑️generated/r359-auth"),pin="8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e";
const files=await readPinnedStandaloneIfcSite(root,pin);
const once=(text:string,anchor:string,replacement:string)=>{
  assert.equal(text.split(anchor).length,2,"unique source anchor: "+anchor);
  return text.replace(anchor,()=>replacement);
};
let chunk=files.get("ifc-chunk-tprjqca1.js")!.toString(),worker=files.get("edition-worker.js")!.toString(),app=files.get("app.js")!.toString();
const abba=process.argv.includes("--abba");
if(abba)chunk=once(chunk,'async function o(On,Pn,Ln){','async function o(On,Pn,Ln){if(!globalThis.__ifcPhase||Ln!=="triangulation-repair")return __ifcOriginalSteps(On,Pn,Ln);let start=performance.now();try{return await __ifcOriginalSteps(On,Pn,Ln)}finally{globalThis.__ifcPhase("geometry-step",{phase:Ln,duration:performance.now()-start})}}async function __ifcOriginalSteps(On,Pn,Ln){');
if(!abba){
chunk=once(chunk,'async function o(On,Pn,Ln){','async function o(On,Pn,Ln){if(!globalThis.__ifcPhase||!["triangulation-source","vertices","triangulation-normals","pn-indices","triangles","triangulation-validation","triangulation-repair","indexed-colours"].includes(Ln))return __ifcOriginalSteps(On,Pn,Ln);let start=performance.now();if(Ln==="triangulation-validation")globalThis.__ifcYield={count:0,ms:0};if(Ln==="triangulation-repair"){globalThis.__ifcRepair={cross:0,candidates:0,exact:0,scan:0,integer:0,axis:0};globalThis.__ifcPhase("repair-start")}try{return await __ifcOriginalSteps(On,Pn,Ln)}finally{globalThis.__ifcPhase("geometry-step",{phase:Ln,duration:performance.now()-start,...Ln==="triangulation-validation"?{yields:globalThis.__ifcYield,inputs:globalThis.__ifcInputs}:Ln==="triangulation-repair"?{repair:globalThis.__ifcRepair}:{}})}}async function __ifcOriginalSteps(On,Pn,Ln){');
chunk=once(chunk,'if(await f.yieldContinuation(),On.signal?.aborted)throw new e("io.cancelled","Exchange cancelled")','let __start=performance.now();await f.yieldContinuation();if(Pn==="triangulation-validation"&&globalThis.__ifcYield){globalThis.__ifcYield.count++;globalThis.__ifcYield.ms+=performance.now()-__start}if(On.signal?.aborted)throw new e("io.cancelled","Exchange cancelled")');
chunk=once(chunk,'*topologySteps(On,Pn,Ln,wn=!0,Bn=!1){let gn=', '*topologySteps(On,Pn,Ln,wn=!0,Bn=!1){if(globalThis.__ifcPhase){globalThis.__ifcInputs={triangles:On,rows:this.rows.length,index:0,point:0};let __index=Pn,__point=Ln;Pn=(...x)=>(globalThis.__ifcInputs.index++,__index(...x));Ln=(...x)=>(globalThis.__ifcInputs.point++,__point(...x))}let gn=');
chunk=once(chunk,'kn=function*(jn,_n,Zn,ea,na,Kn){let aa=gn(jn,_n);','kn=function*(jn,_n,Zn,ea,na,Kn){globalThis.__ifcRepair&&(globalThis.__ifcRepair.cross++);let aa=gn(jn,_n);');
chunk=once(chunk,'if(aa!==void 0&&[0,1,2].every((ia)=>ia===aa||jn[ia]===Zn[ia]))return[0n,0n,0n];','if(aa!==void 0&&[0,1,2].every((ia)=>ia===aa||jn[ia]===Zn[ia])){globalThis.__ifcRepair&&(globalThis.__ifcRepair.axis++);return[0n,0n,0n]}');
chunk=once(chunk,'let $n=_n.map((ia,Qn)=>BigInt(ia)-BigInt(jn[Qn])),ta=Zn.map((ia,Qn)=>BigInt(ia)-BigInt(jn[Qn]));','globalThis.__ifcRepair&&(globalThis.__ifcRepair.integer++);let $n=_n.map((ia,Qn)=>BigInt(ia)-BigInt(jn[Qn])),ta=Zn.map((ia,Qn)=>BigInt(ia)-BigInt(jn[Qn]));');
chunk=once(chunk,'if(++Mn>20000){Un=!0;return}', 'globalThis.__ifcRepair&&(globalThis.__ifcRepair.exact++);if(++Mn>20000){Un=!0;return}');
chunk=once(chunk,'for(let jn=0;jn<this.indices.length;jn+=3){yield;let _n=this.indices.slice(jn,jn+3),Zn=_n.map(Pn)', 'for(let jn=0;jn<this.indices.length;jn+=3){yield;globalThis.__ifcRepair&&(globalThis.__ifcRepair.scan++);let _n=this.indices.slice(jn,jn+3),Zn=_n.map(Pn)');
chunk=once(chunk,'for(let da of Wn.values()){yield;let zn=da[0].point', 'for(let da of Wn.values()){yield;globalThis.__ifcRepair&&(globalThis.__ifcRepair.candidates++);let zn=da[0].point');
chunk=once(chunk,'if(ya.directWriterEligible()){let ma=ya.writerSession', 'if(ya.directWriterEligible()){globalThis.__ifcPhase?.("writer-path",{direct:true});let ma=ya.writerSession');
chunk=once(chunk,'}else{await o(ya.verticesSteps(),wn,"vertices")','}else{globalThis.__ifcPhase?.("writer-path",{direct:false});await o(ya.verticesSteps(),wn,"vertices")');
}
chunk=once(chunk,'let{snapshot:bn,collinear:Un,hasCoordinates:Mn}=await Zr(On,kn);','globalThis.__ifcPhase?.("parse-start");let{snapshot:bn,collinear:Un,hasCoordinates:Mn}=await Zr(On,kn);globalThis.__ifcPhase?.("parse-end");');
chunk=once(chunk,'let Gn=await I.#d(bn,kn);return Gn.#a=Un,Gn.#t=Mn,{snapshot:bn,geometry:await gd(Gn,vn,Dn)}','let Gn=await I.#d(bn,kn);Gn.#a=Un,Gn.#t=Mn;globalThis.__ifcPhase?.("geometry-start");let __geometry=await gd(Gn,vn,Dn);globalThis.__ifcPhase?.("geometry-end");return{snapshot:bn,geometry:__geometry}');
worker='const __phaseChannel=new BroadcastChannel("ifc-phase-trace");globalThis.__ifcPhase=(name,extra)=>__phaseChannel.postMessage({name,epoch:performance.timeOrigin+performance.now(),...extra});\n'+worker;
worker=once(worker,'if(n.kind==="ifc4x3-preview"){try{let a=n.source,i=await xn(a),l=', 'if(n.kind==="ifc4x3-preview"){try{globalThis.__ifcPhase("worker-request");let a=n.source,i=await xn(a),l=');
worker=once(worker,'sn.postMessage({kind:"ifc4x3-preview",...i,...l?{sourceIdentity:l}:{}});return','globalThis.__ifcPhase("post-start",{mode:"fallback",entities:i.snapshot.entities.length});sn.postMessage({kind:"ifc4x3-preview",...i,...l?{sourceIdentity:l}:{}});globalThis.__ifcPhase("post-return",{mode:"fallback"});return');
worker=once(worker,'sn.postMessage({kind:"ifc4x3-complete",geometry:i.geometry,...l?{sourceIdentity:l}:{}})','globalThis.__ifcPhase("post-start",{entities:i.snapshot.entities.length,batches:s.batches.length,geometryKeys:Object.keys(i.geometry)});sn.postMessage({kind:"ifc4x3-complete",geometry:i.geometry,...l?{sourceIdentity:l}:{}});globalThis.__ifcPhase("post-return")');
app=once(app,'let re=v.text??await z(X.stream(),X.size,N),le=!1,se=', 'window.__ifcMark("intake-start");let re=v.text??await z(X.stream(),X.size,N);window.__ifcMark("intake-end");let le=!1,se=');
app=once(app,'ce=se?.snapshot??await sn(re,N),Ae=', 'ce=(window.__ifcMark("worker-await-end"),se?.snapshot??await sn(re,N)),Ae=');
app=once(app,'kE({source:Ae?{edition:J,history:Ae}:{edition:J,snapshot:Ne},placed:it,','window.__ifcMark("preview-prepared");kE({source:Ae?{edition:J,history:Ae}:{edition:J,snapshot:Ne},placed:it,');
let candidate=chunk;
candidate=once(candidate,'let Qn=ea[ia],Jn=ea[(ia+1)%3],ra=[];for(let da of Wn.values()){yield;', 'let Qn=ea[ia],Jn=ea[(ia+1)%3],ra=[],__reject=!On&&(Number(Qn[0]!==Jn[0])+Number(Qn[1]!==Jn[1])+Number(Qn[2]!==Jn[2])!==1)&&!(Number.isSafeInteger(Qn[0])&&Number.isSafeInteger(Qn[1])&&Number.isSafeInteger(Qn[2])&&Number.isSafeInteger(Jn[0])&&Number.isSafeInteger(Jn[1])&&Number.isSafeInteger(Jn[2]));for(let da of Wn.values()){yield;if(__reject){globalThis.__ifcRepair&&(globalThis.__ifcRepair.skip=(globalThis.__ifcRepair.skip??0)+1);continue}');
if(abba)candidate=once(candidate,'globalThis.__ifcRepair&&(globalThis.__ifcRepair.skip=(globalThis.__ifcRepair.skip??0)+1);','');
const assets=new Map([["app.js",app],["edition-worker.js",worker],["ifc-chunk-tprjqca1.js",chunk]]);
const fidelity=process.argv.includes("--fidelity"),cancel=process.argv.includes("--cancel"),paired=process.argv.includes("--paired"),useCandidate=process.argv.includes("--candidate");let instrumented=true,activeCandidate=false;
const large=process.argv.includes("--landscaping");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/",large?"official-cert/Building-Landscaping.ifc":"official/beam-curved-i-shape-tessellated.ifc");
const fixtureSha=large?"93253acebf6c2d9bfeb1300c3c8d2fdf663ea24746e5cddb8392aaf50f9a0ca8":"aaf49fa0c33cb7d19d53b9d5f6e8a3f2d7c79356238eff3b973a10f2cfff0fd7";
let bytes=await Bun.file(fixture).bytes();
assert.equal(createHash("sha256").update(bytes).digest("hex"),fixtureSha);assert.equal(bytes.length,large?1073991:356818);
if(process.argv.includes("--malformed")){assert.ok(large);const raw=new TextDecoder().decode(bytes),start=raw.indexOf("IFCTRIANGULATEDFACESET(#44,"),end=raw.indexOf(";",start);assert.ok(start>=0&&end>start);const record=once(raw.slice(start,end),")),$,((1,2,3),",")),$,((1,1,3),");bytes=new TextEncoder().encode(raw.slice(0,start)+record+raw.slice(end))}
const actualSha=createHash("sha256").update(bytes).digest("hex");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const {server,origin}=await serveStaticSite(root);
let browser;
try{
 browser=await chromium.launch();
 const page=await browser.newPage({viewport:{width:1280,height:900},serviceWorkers:"block",acceptDownloads:true});
 await page.route("**/*",async route=>{const name=new URL(route.request().url()).pathname.split("/").pop()!;const content=name==="ifc-chunk-tprjqca1.js"&&activeCandidate?candidate:assets.get(name);if(instrumented&&content!==undefined)return route.fulfill({status:200,contentType:"text/javascript",body:content});return route.continue()});
 await page.addInitScript(({capture,cancel}:{capture:boolean,cancel:boolean})=>{
   const w=window as any; w.__ifcEvents=[];w.__ifcMark=(name:string,extra={})=>{if(w.__ifcEvents.length<500)w.__ifcEvents.push({name,epoch:performance.timeOrigin+performance.now(),...extra})};
   const channel=new BroadcastChannel("ifc-phase-trace");channel.onmessage=e=>{if(w.__ifcEvents.length<500)w.__ifcEvents.push(e.data);if(cancel&&e.data.name==="repair-start"&&!w.__didCancel){const button=document.querySelector("#cancel") as HTMLButtonElement;if(button&&!button.disabled){w.__didCancel=true;w.__ifcMark("cancel-click");button.click()}}};
   const Native=Worker;w.Worker=class extends Native {constructor(...args:any[]){super(args[0],args[1]);const parts:any[]=[];this.addEventListener("message",e=>{if(capture&&["ifc4x3-header","ifc4x3-batch"].includes(e.data?.kind))parts.push(e.data);if(e.data?.kind==="ifc4x3-complete"||e.data?.kind==="ifc4x3-preview"){if(capture)w.__ifcResult=e.data.kind==="ifc4x3-preview"?e.data:{kind:"batched",parts,complete:e.data};w.__ifcMark("complete-received",{mode:e.data.kind})}})}};
   let previous=performance.now();setInterval(()=>{let now=performance.now();if(w.__ifcEvents.length<500)w.__ifcMark("heartbeat",{gap:now-previous});previous=now},100);
   const C=CanvasRenderingContext2D.prototype,draw=C.drawImage,fill=C.fill;
   let pending=false;function mark(canvas:HTMLCanvasElement){if(canvas.id==="view"&&!pending){pending=true;requestAnimationFrame(()=>{pending=false;w.__ifcMark("canvas-raf")})}}
   C.drawImage=function(...args:any[]){const result=Reflect.apply(draw,this,args);mark(this.canvas);return result};
   C.fill=function(...args:any[]){const result=Reflect.apply(fill,this,args);mark(this.canvas);return result};
   new PerformanceObserver(list=>{for(const entry of list.getEntries())w.__ifcMark("longtask",{duration:entry.duration})}).observe({type:"longtask",buffered:true});
 },{capture:fidelity||abba,cancel});
 const comparisons=[];
 for(let n=0;n<(abba?4:2);n++){
  instrumented=abba||!fidelity||n===1;activeCandidate=abba?(n===1||n===2):useCandidate&&((fidelity||cancel||paired)?n===1:true);
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.waitForFunction(()=>typeof (document.querySelector("#file") as any)?.onchange==="function"&&!document.querySelector("#loader-status")?.textContent);
  await page.evaluate(()=>{(window as any).__ifcEvents=[];(window as any).__ifcMark("upload-start")});
  await page.locator("#file").setInputFiles({name:basename(fixture),mimeType:"application/x-ifc",buffer:Buffer.from(bytes)});
  if(cancel){
   await page.waitForFunction(()=>(window as any).__didCancel===true,null,{timeout:30000});
   await page.waitForFunction(()=>(document.querySelector("#cancel") as HTMLButtonElement).disabled,null,{timeout:5000});
   assert.equal(await page.locator("#export").isDisabled(),true);
   const cancellationEvidence=await page.evaluate(()=>{const a=(window as any).__ifcEvents;const clicked=a.find((e:any)=>e.name==="cancel-click");return {beforeRepairDone:a.some((e:any)=>e.phase==="triangulation-repair"&&e.epoch<=clicked.epoch),completion:a.some((e:any)=>e.name==="complete-received"&&e.epoch<=clicked.epoch)}});assert.deepEqual(cancellationEvidence,{beforeRepairDone:false,completion:false});
   await page.locator("#file").setInputFiles({name:basename(fixture),mimeType:"application/x-ifc",buffer:Buffer.from(bytes)});
   await page.waitForFunction(()=>/^Ready/.test(document.querySelector("#status")?.textContent??"")&&!(document.querySelector("#export") as HTMLButtonElement).disabled,null,{timeout:30000});
   console.log(JSON.stringify({cancellation:n,candidate:activeCandidate,reopened:true,status:await page.locator("#status").textContent()}));continue;
  }
  await page.waitForFunction((fidelity:boolean)=>/^Ready/.test(document.querySelector("#status")?.textContent??"")&&!(document.querySelector("#export") as HTMLButtonElement).disabled&&(fidelity||!!(window as any).__ifcEvents.find((e:any)=>e.name==="preview-prepared")),fidelity,{timeout:30000});
  if(fidelity||abba){
   await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden")&&!!(window as any).__ifcResult,null,{timeout:30000});
   if(abba)await page.waitForFunction(()=>{const a=(window as any).__ifcEvents,p=a.find((x:any)=>x.name==="preview-prepared");return p&&a.some((x:any)=>x.name==="canvas-raf"&&x.epoch>=p.epoch)},null,{timeout:30000});
   const timing=abba?await page.evaluate(()=>{const a=(window as any).__ifcEvents,get=(name:string)=>a.find((x:any)=>x.name===name),prepared=get("preview-prepared");return {repair:a.filter((x:any)=>x.phase==="triangulation-repair").reduce((n:number,x:any)=>n+x.duration,0),geometry:get("geometry-end").epoch-get("geometry-start").epoch,upload:a.find((x:any)=>x.name==="canvas-raf"&&x.epoch>=prepared.epoch).epoch-get("upload-start").epoch}}):undefined;
   const evidence=await page.evaluate(async()=>{
    await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
    const hash=async(data:BufferSource)=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",data))).map(x=>x.toString(16).padStart(2,"0")).join("");
    const result=(window as any).__ifcResult,canvas=document.querySelector("#view") as HTMLCanvasElement;
    return {worker:await hash(new TextEncoder().encode(JSON.stringify(result,(_,value)=>typeof value==="bigint"?"bigint:"+value:value))),pixels:await hash(canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data),width:canvas.width,height:canvas.height,status:document.querySelector("#status")?.textContent,entities:result.snapshot?.entities.length,kind:result.kind};
   });
   const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
   const native=await Bun.file((await download.path())!).bytes();
   comparisons.push({...evidence,native:createHash("sha256").update(native).digest("hex"),nativeBytes:native.length});
   if(abba)console.log(JSON.stringify({trial:n,candidate:activeCandidate,timing}));
   continue;
  }
  await page.waitForFunction(()=>{const a=(window as any).__ifcEvents;const p=a.find((x:any)=>x.name==="preview-prepared");return p&&a.some((x:any)=>x.name==="canvas-raf"&&x.epoch>=p.epoch)&&document.querySelector("#frame-controls")?.hasAttribute("hidden")},null,{timeout:30000});
  await page.waitForFunction(()=>{const a=(window as any).__ifcEvents;return a.some((x:any)=>x.name==="post-start")&&a.some((x:any)=>x.name==="post-return")},null,{timeout:2000}).catch(()=>{});
  const events=await page.evaluate(()=>(window as any).__ifcEvents);
  console.log(JSON.stringify({trial:n,candidate:activeCandidate,fixtureSha256:fixtureSha,events}));
  for(const name of ["intake-start","intake-end","worker-request","parse-start","parse-end","geometry-start","geometry-end","post-start","post-return","complete-received","worker-await-end","preview-prepared","canvas-raf"])assert.ok(events.some((e:any)=>e.name===name),name);
 }
 if(fidelity||abba){for(const result of comparisons)assert.deepEqual(comparisons[0],result);assert.equal(comparisons[0].native,actualSha);console.log(JSON.stringify({fixtureSha256:fixtureSha,actualSha,fidelity:comparisons}));}
 await readPinnedStandaloneIfcSite(root,pin);
}finally{await browser?.close();await closeStaticSite(server)}
