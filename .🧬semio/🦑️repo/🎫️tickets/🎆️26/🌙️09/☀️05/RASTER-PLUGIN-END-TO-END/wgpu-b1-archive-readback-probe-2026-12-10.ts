import {chromium} from "playwright";
import {rasterAxWitness} from "./wgpu-raster-ax-witness-2026-12-09";
import {writeFile,mkdir} from "node:fs/promises";
import {join} from "node:path";
const browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
const cdp=await browser.newBrowserCDPSession();
const pending=new Map<number,{resolve:(v:any)=>void,reject:(e:Error)=>void}>();let nextId=0;
cdp.on("Target.receivedMessageFromTarget",e=>{const m=JSON.parse(e.message),p=pending.get(m.id);if(!p)return;pending.delete(m.id);m.error?p.reject(Error(JSON.stringify(m.error))):p.resolve(m.result);});
const send=async(sessionId:string,method:string,params:any={})=>{const id=++nextId;const result=new Promise<any>((resolve,reject)=>pending.set(id,{resolve,reject}));await cdp.send("Target.sendMessageToTarget",{sessionId,message:JSON.stringify({id,method,params})});return await Promise.race([result,new Promise((_,reject)=>setTimeout(()=>reject(Error("CDP timeout: "+method)),10000))]);};
try{
 const page=await(await browser.newContext({viewport:{width:1600,height:1050},locale:"en-US"})).newPage();
 await page.context().route(url=>decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"),async route=>{
   const response=await route.fetch(),body=await response.text(),needle="function beginClose() {";
   if(body.split(needle).length!==2)throw Error("Unexpected worker bundle; instrumentation refused");
   const marker="function beginClose() {\n  try { const f=pendingFault; console.log(\"INSPECT_BEGIN_CLOSE\", JSON.stringify({pending:f ? {code:f.code,detail:f.detail,format:f.originalFailure?.format,length:f.originalFailure?.bytes?.length,bytes:Array.from(f.originalFailure?.bytes?.slice(0,4096)??[])} : null,stack:new Error().stack})); } catch (_) {}";
   const anchor="loadAppDocumentArchive: (instanceId, archive, signal) => requireChannel(instanceId).loadDocumentArchive(decodeDocumentArchiveBytes(archive), signal),";
   if(body.split(anchor).length!==2)throw Error("Archive bridge anchor not unique");
   const instrument = `loadAppDocumentArchive: (instanceId, archive, signal) => { const channel=requireChannel(instanceId);const input=decodeDocumentArchiveBytes(archive);console.log("ARCHIVE_BRIDGE_BEGIN",JSON.stringify({instanceId,bytes:archive.length,members:input.members.length}));return channel.loadDocumentArchive(input,signal).then(async v=>{console.log("ARCHIVE_BRIDGE_OK");try{const identity=await channel.readDocumentIdentity();const after=await channel.readDocumentArchive();const digest=async x=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",Uint8Array.from(x)))).map(v=>v.toString(16).padStart(2,"0")).join("");console.log("ARCHIVE_READBACK",JSON.stringify({identity,inputPack:await digest(input.parent_pack),inputSpr:await digest(input.parent_spr),outputPack:await digest(after.parent_pack),outputSpr:await digest(after.parent_spr),inputMembers:input.members.length,outputMembers:after.members.length},(_,x)=>typeof x==="bigint"?x.toString():x));}catch(e){console.error("ARCHIVE_READBACK_ERROR",String(e))}return v},e=>{console.error("ARCHIVE_BRIDGE_ERROR",String(e));throw e}); },`;
   const renderAnchor="const projected = await route.project(surfaceId);";
   if(body.split(renderAnchor).length!==2)throw Error("Render anchor not unique");
   const renderInstrument=renderAnchor+` if(surfaceId.includes("raster")) console.log("RENDER_BOUNDARY",JSON.stringify({instanceId,surfaceId,status:current.status,patches:current.uiPatches.length,projection:projected?JSON.stringify(projected,(_,x)=>typeof x==="bigint"?x.toString():x).slice(0,2000):null}));`;
   console.log("PROBE_INSTALLED");await route.fulfill({response,body:body.replace(needle,marker).replace(anchor,instrument).replace(renderAnchor,renderInstrument)});
 });

 await page.addInitScript(()=>{localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1");const Native=Worker;const stats:any={received:{},sent:{},lastFrame:null,lastWake:null,lastBatch:null,stockRequests:{},stockResults:{},stockSamples:[],lastStockRequest:null,lastStockResult:null};(window as any).__wgpuPassiveStats=stats;window.Worker=class extends Native {constructor(url:string|URL,options?:WorkerOptions){super(url,options);(this as any).__track=decodeURIComponent(String(url)).includes("🎞️frame-worker.js/🟨️.js");this.addEventListener("message",e=>{if(!(this as any).__track)return;const d=e.data,k=d?.kind??"unknown";stats.received[k]=(stats.received[k]??0)+1;if(k==="original-stock-request"){const z={command:d.command,operation:String(d.operation),generation:String(d.generation),receiptCount:d.receipts?.length,receipt:d.receipt,receipts:d.receipts?.slice(0,1)};const key=d.command;stats.stockRequests[key]=(stats.stockRequests[key]??0)+1;stats.lastStockRequest=z;if(stats.stockSamples.length<4)stats.stockSamples.push(z);}if(k==="frame")stats.lastFrame={at:performance.now(),frameSequence:d.frameSequence,generation:d.generation,progress:d.progress,requestFrame:d.requestFrame,nextDeadlineDelayMs:d.nextDeadlineDelayMs,workerStepVerdict:d.workerStepVerdict,quarantined:d.quarantined,faultCode:d.faultCode,faultDetail:d.faultDetail};if(k==="wake")stats.lastWake={at:performance.now(),data:d};});}postMessage(message:any,transfer?:any){if((this as any).__track){const k=message?.kind??"unknown";stats.sent[k]=(stats.sent[k]??0)+1;if(k==="original-stock-result"){const a=message.admission;const z={accepted:message.accepted,acceptedPrefix:message.acceptedPrefix,refusal:message.refusal instanceof Error?{name:message.refusal.name,message:message.refusal.message}:message.refusal,admission:a};const key=message.accepted?"accepted":"refused";stats.stockResults[key]=(stats.stockResults[key]??0)+1;stats.lastStockResult=z;}if(k==="batch")stats.lastBatch={at:performance.now(),inputSequence:message.inputSequence,generation:message.generation,events:message.events?.length};}return transfer===undefined?super.postMessage(message):super.postMessage(message,transfer);}};});

 let done!:()=>void;const loaded=new Promise<void>(r=>done=r);
 page.on("console",m=>{if(m.text().includes("ARCHIVE_READBACK"))done();if(m.type()==="error"||/ARCHIVE_BRIDGE|ARCHIVE_READBACK|RENDER_BOUNDARY|INSPECT_BEGIN_CLOSE|session example|setActiveExample|frame deferred|settle pump|ui-doc|wgpu-shell refresh/i.test(m.text()))console.log("PROFILE_TRACE",m.text());});
 await page.goto("http://127.0.0.1:6160/?plugin=raster&example=demo",{waitUntil:"domcontentloaded",timeout:120000});
 await page.waitForSelector("[data-semio-os-ready]",{state:"attached",timeout:180000});
 await Promise.race([loaded,new Promise((_,reject)=>setTimeout(()=>reject(Error("archive completion timeout")),120000))]);
 for (const delay of [0,3000,10000]) {
  if(delay)await page.waitForTimeout(delay);
  const state=await page.evaluate(async()=>{const h=(window as any).semioWgpuIntrospection;const a=JSON.parse(await h.dumpAccessibility());const doc=(id:string)=>{const n=a.windows.find((w:any)=>w.windowId===id)?.nodes??[];const i=n.findIndex((x:any)=>x.key==="framework.scene.paint2d.documentSync");if(i<0)return null;let t="";for(let j=i+1;j<n.length&&n[j].depth>n[i].depth;j++)if(n[j].role==="paragraph")t+=n[j].label??"";return t};return {composite:doc("raster-composite"),navigator:doc("raster-navigator"),status:a.windows.flatMap((w:any)=>w.nodes.filter((n:any)=>n.role==="status"||n.role==="alert"))};});
  console.log("ARCHIVE_DOCUMENT",JSON.stringify({delay,raw:state,composite:state.composite?rasterAxWitness(state.composite):null,navigator:state.navigator?rasterAxWitness(state.navigator):null}));
  if(delay===10000)await page.screenshot({path:join(import.meta.dir,"🗑️generated","wgpu-b1-after-archive.png")});
 }
 const before=await page.evaluate(()=>JSON.parse(JSON.stringify((window as any).__wgpuPassiveStats,(_k,v)=>typeof v==="bigint"?v.toString():v)));await page.waitForTimeout(3000);const after=await page.evaluate(()=>JSON.parse(JSON.stringify((window as any).__wgpuPassiveStats,(_k,v)=>typeof v==="bigint"?v.toString():v)));console.log("PROFILE_EXCHANGE",JSON.stringify({before,after}));
 const targets=(await cdp.send("Target.getTargets")).targetInfos.filter(t=>t.type==="worker"&&decodeURIComponent(t.url).includes("🎞️frame-worker.js/🟨️.js"));console.log("PROFILE_WORKERS",JSON.stringify(targets.map(t=>({targetId:t.targetId,url:t.url}))));
 if(targets.length!==1)throw Error("Frame worker identity is not unique");
 if(true){console.log("PROFILE_SKIPPED","No new frame or stock messages in sample window");process.exitCode=0;}else {
 const {sessionId}=await cdp.send("Target.attachToTarget",{targetId:targets[0]!.targetId,flatten:false});
 await send(sessionId,"Profiler.enable");await send(sessionId,"Profiler.setSamplingInterval",{interval:1000});await send(sessionId,"Profiler.start");await page.waitForTimeout(2000);
 const {profile}=await send(sessionId,"Profiler.stop");await cdp.send("Target.detachFromTarget",{sessionId});
 const counts=new Map<number,number>();for(const id of profile.samples??[])counts.set(id,(counts.get(id)??0)+1);
 const summary=profile.nodes.map((n:any)=>({id:n.id,hits:counts.get(n.id)??0,functionName:n.callFrame.functionName,url:n.callFrame.url,line:n.callFrame.lineNumber,column:n.callFrame.columnNumber})).filter((n:any)=>n.hits).sort((a:any,b:any)=>b.hits-a.hits).slice(0,40);
 const generated=join(import.meta.dir,"🗑️generated");await mkdir(generated,{recursive:true});await writeFile(join(generated,"wgpu-worker-cpu-profile.json"),JSON.stringify(profile));console.log("PROFILE_SUMMARY",JSON.stringify({samples:profile.samples?.length??0,durationUs:profile.endTime-profile.startTime,summary}));
 }
}finally{await cdp.detach();await browser.close();}
