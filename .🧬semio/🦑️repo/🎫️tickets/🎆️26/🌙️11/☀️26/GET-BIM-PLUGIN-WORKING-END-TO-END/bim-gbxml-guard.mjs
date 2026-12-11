import {appendFileSync} from "node:fs";

export function guardDecisionV1(state,now=Date.now()) {
 const h=state?.host;
 if(!Number.isFinite(state?.atMs)||now-state.atMs>6000||state.atMs>now+1000||!h||!Number.isFinite(h.availableMegabytes)||!["normal","warn","critical"].includes(h.pressure)) return "unavailable";
 if(h.availableMegabytes<=2048) return "available";
 if(h.pressure==="critical"||(h.pressure==="warn"&&h.swapOutMegabytesPerSecond>=32)) return "pressure";
 if(h.pressure==="warn"&&!Number.isFinite(h.swapOutMegabytesPerSecond)) return "unavailable";
 return "continue";
}
export function processRowsV1(rows,root,footprint) {
 const byPid=new Map(rows.map(row=>[row.pid,row]));if(!byPid.has(root))return [];
 const children=new Map();for(const row of rows){const list=children.get(row.ppid)??[];list.push(row.pid);children.set(row.ppid,list)}
 const pending=[root],seen=new Set(),result=[];
 while(pending.length&&result.length<64){const pid=pending.shift();if(seen.has(pid))continue;seen.add(pid);const row=byPid.get(pid);if(!row)continue;let bytes=null;try{bytes=footprint?.(pid)??null}catch{}result.push({pid,ppid:row.ppid,name:row.name.slice(0,160),rssBytes:row.kilobytes*1024,footprintBytes:bytes});pending.push(...children.get(pid)??[])}
 return result;
}
export function browserFootprintDecisionV1(rows, rootPid, growthBytes, baseline) {
 const matches=rows.filter(row=>row.ppid===rootPid&&row.name==="Google Chrome for Testing");
 const current=matches[0];
 if(matches.length!==1||!Number.isFinite(current.footprintBytes)||current.footprintBytes<=0||(baseline&&baseline.pid!==current.pid)) return {baseline,decision:"browser-footprint-unavailable"};
 const base=baseline??{pid:current.pid,bytes:current.footprintBytes};
 return {baseline:base,decision:current.footprintBytes-base.bytes>=growthBytes?"browser-growth":"continue"};
}
export function watchGbxmlActorTerminalV1(page) {
 let fail;
 const failed=new Promise(resolve=>{fail=resolve;});
 const observe=message=>{
  if(message.type()!=="error")return;
  const text=message.text();
  if(text.startsWith("undeclared refusal actor.poll.failed: original-turn.native-return-refused:")||
   text.startsWith("typed-operation progress refresh failed Error: actor-poll.terminal"))fail(text.split("\n",1)[0].slice(0,1024));
 };
 page.on("console",observe);
 return {failed,dispose:()=>page.off("console",observe)};
}

export function waitForGbxmlResultV1(work,stopped,actorFailed) {
 if(stopped===undefined&&actorFailed===undefined)return work;
 const pending=[work];
 if(stopped!==undefined)pending.push(stopped.then(reason=>{throw new Error(`gbXML protective guard: ${reason}`);}));
 if(actorFailed!==undefined)pending.push(actorFailed.then(reason=>{throw new Error(`gbXML actor stopped: ${reason}`);}));
 return Promise.race(pending);
}
const bounded=(promise,ms)=>new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(new Error("diagnostic timeout")),ms);Promise.resolve(promise).then(value=>{clearTimeout(timer);resolve(value)},error=>{clearTimeout(timer);reject(error)})});

export async function startGbxmlGuardV1({browser,page,readState,logPath,intervalMs=1000,readProcessRows,footprint,processIntervalMs=2000,closeTimeoutMs=3000,browserGrowthBytes}) {
 let signalStop;const stopSignal=new Promise(resolve=>{signalStop=resolve});
 const context=page.context(), root=await browser.newBrowserCDPSession();
 const sessions=new Map(),pending=new Map(); let browserBaseline; let sequence=0,stopped=false,sampling=false,count=0,consoleCount=0,stageCount=0,memoryCount=0,lastMemoryWritten=0,lastGuestMemory,stage,reason,closing,processSampling=false,processCount=0;
 const write=(value)=>{try {appendFileSync(logPath,JSON.stringify({atMs:Date.now(),...value})+"\n")}catch(error){console.error("gbXML diagnostic write failed",String(error))}};
 let receiptCount=0;
 const onConsole=message=>{
  if(stopped)return;
  const body=message.text(),now=Date.now(),match=body.match(/bim-export-(?:gbxml-[a-z-]+|encode)/i);
  if(receiptCount<8){
   const receipt=body.match(/\[TRACE\] original lifecycle receipt mismatch axis=(items|copy|capacity|release) whole=([0-9]{1,20}) before=([0-9]{1,20}) after=([0-9]{1,20}) site=([^\s]{1,160}:[0-9]{1,10}:[0-9]{1,10})(?=\s|$)/);
   if(receipt){
    const [,axis,whole,before,after,site]=receipt;
    receiptCount++;
    write({kind:"lifecycle-receipt-mismatch",axis,whole,before,after,site});
   }
  }
  const stageChanged=!!match&&match[0]!==stage;
  if(match)stage=match[0];
  if(body.includes("[TRACE] guest linear memory")){
   lastGuestMemory={observedAtMs:now,message:body.slice(0,512),stage};
   if(memoryCount<256&&(memoryCount===0||now-lastMemoryWritten>=1000)){memoryCount++;lastMemoryWritten=now;write({kind:"guest-memory",...lastGuestMemory})}
  }
  if(consoleCount<256&&/reactor more-work streak|bim-export-gbxml|bim-export-encode/i.test(body)){consoleCount++;write({kind:"actor-progress",message:body.slice(0,2000)})}
  else if(stageChanged&&stageCount<256){stageCount++;write({kind:"actor-progress",message:body.slice(0,2000)})}
 };
 page.on("console",onConsole);
 root.on("Target.receivedMessageFromTarget",event=>{
  let value;try{value=JSON.parse(event.message)}catch{return}
  const key=`${event.sessionId}:${value.id}`,wait=pending.get(key);if(!wait)return;pending.delete(key);value.error?wait.reject(new Error(value.error.message)):wait.resolve(value.result);
 });
 async function sample(){
  if(stopped||sampling||count>=600)return;sampling=true;count++;
  try {
   const {targetInfos}=await bounded(root.send("Target.getTargets"),700);
   const targets=targetInfos.filter(t=>["page","worker","shared_worker","service_worker"].includes(t.type)).slice(0,16);
   const live=new Set(targets.map(target=>target.targetId));
   for(const [target,id] of sessions)if(!live.has(target)){sessions.delete(target);void root.send("Target.detachFromTarget",{sessionId:id}).catch(()=>{})}
   const result=await Promise.all(targets.map(async t=>{
    try {
     let id=sessions.get(t.targetId);if(!id){id=(await bounded(root.send("Target.attachToTarget",{targetId:t.targetId,flatten:false}),700)).sessionId;sessions.set(t.targetId,id)}
     const n=++sequence,key=`${id}:${n}`;
     const response=new Promise((resolve,reject)=>pending.set(key,{resolve,reject}));
     let heap;try{await bounded(root.send("Target.sendMessageToTarget",{sessionId:id,message:JSON.stringify({id:n,method:"Runtime.getHeapUsage"})}),700);heap=await bounded(response,700)}finally{pending.delete(key)}
     return {id:t.targetId,type:t.type,url:t.url.slice(0,256),heap};
    } catch(error){return {id:t.targetId,type:t.type,error:String(error).slice(0,200)}}
   }));
   const progress=await bounded(page.evaluate(()=>Array.from(document.querySelectorAll("progress,[role=progressbar],[data-semio-command-stall-progress]"),e=>({label:e.getAttribute("aria-label")?.slice(0,256),title:e.getAttribute("title")?.slice(0,256),value:e.getAttribute("value"),max:e.getAttribute("max")})).slice(0,32)),700).catch(()=>[]);
   if(!stopped)write({kind:"sample",targets:result,progress});
  }catch(error){if(!stopped)write({kind:"sample-error",error:String(error).slice(0,200)})}finally{sampling=false}
 }
 async function sampleProcesses(){
  if(stopped||processSampling||processCount>=300||!readProcessRows)return;processSampling=true;processCount++;
  try {
   const rows=processRowsV1(await bounded(readProcessRows(),1500),process.pid,footprint);
   if(stopped)return;
   write({kind:"processes",root:process.pid,rows});
   if(browserGrowthBytes!==undefined) {
    const {baseline,decision}=browserFootprintDecisionV1(rows,process.pid,browserGrowthBytes,browserBaseline);
    browserBaseline=baseline;
    if(decision!=="continue")await protect(decision);
   }
  } catch(error) {
   if(!stopped)write({kind:"process-error",error:String(error).slice(0,200)});
   if(browserGrowthBytes!==undefined)await protect("browser-footprint-unavailable");
  } finally {processSampling=false}
 }
 async function check(){
  if(stopped)return;
  let state;try{state=readState()}catch{}
  const decision=guardDecisionV1(state);
  write({kind:"host",decision,wardenAtMs:state?.atMs,host:state?.host&&{pressure:state.host.pressure,availableMegabytes:state.host.availableMegabytes,swapOutMegabytesPerSecond:state.host.swapOutMegabytesPerSecond}});
  if(decision!=="continue")await protect(decision);
 }
 async function protect(decision){
   if(stopped)return;
   stopped=true;reason=decision;write({kind:"protective-close",reason,stage,lastGuestMemory});signalStop(reason);
   closing=(async()=>{
    const started=Date.now();write({kind:"browser-close-requested"});
    try{await bounded(Promise.resolve().then(()=>browser.close()),closeTimeoutMs);write({kind:"browser-close",status:"closed",elapsedMs:Date.now()-started})}
    catch(error){write({kind:"browser-close",status:String(error).includes("diagnostic timeout")?"timeout":"failed",elapsedMs:Date.now()-started,error:String(error).slice(0,200)});
     const fallback=Date.now();try{await bounded(Promise.resolve().then(()=>context.close()),closeTimeoutMs);write({kind:"context-close",status:"closed",elapsedMs:Date.now()-fallback})}catch(failure){write({kind:"context-close",status:String(failure).includes("diagnostic timeout")?"timeout":"failed",elapsedMs:Date.now()-fallback,error:String(failure).slice(0,200)})}}
   })();
   await closing;
 }
 await check();
 if(!stopped&&browserGrowthBytes!==undefined)await sampleProcesses();
 if(stopped){page.off("console",onConsole);await bounded(root.detach(),500).catch(()=>{});throw new Error(`gbXML protective guard: ${reason}`)}
 write({kind:"export-start"});void sample();if(browserGrowthBytes===undefined)void sampleProcesses();
 const hostTimer=setInterval(()=>void check(),intervalMs),sampleTimer=setInterval(()=>void sample(),intervalMs),processTimer=readProcessRows?setInterval(()=>void sampleProcesses(),processIntervalMs):undefined;
 const stop=async ()=>{clearInterval(hostTimer);clearInterval(sampleTimer);clearInterval(processTimer);stopped=true;page.off("console",onConsole);if(closing)await closing;write({kind:"export-stop",reason:reason??"completed-or-failed",stage,lastGuestMemory});await bounded(root.detach(),500).catch(()=>{});if(reason)throw new Error(`gbXML protective guard: ${reason}`)};
 return Object.assign(stop,{stopped:stopSignal});
}
