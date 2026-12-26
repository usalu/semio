import {writeFileSync} from "node:fs";
const [port,url,out,seconds="20",fresh=""]=process.argv.slice(2);
const v=await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const ws=new WebSocket(v.webSocketDebuggerUrl);await new Promise(r=>ws.onopen=r);
let id=0;const wait=new Map<number,any>();const workers:any[]=[];let t0=Date.now();
const send=(method:string,params:any={},sessionId?:string)=>new Promise<any>((ok,no)=>{const n=++id;wait.set(n,[ok,no]);ws.send(JSON.stringify({id:n,method,params,sessionId}))});
ws.onmessage=e=>{const m=JSON.parse(e.data as string);if(m.id){const p=wait.get(m.id);wait.delete(m.id);m.error?p[1](new Error(JSON.stringify(m.error))):p[0](m.result);return}
 if(m.method==="Target.attachedToTarget"){const s=m.params.sessionId,info=m.params.targetInfo;(async()=>{if(info.type==="worker"){workers.push({s,url:info.url,at:Date.now()-t0});await send("Profiler.enable",{},s).catch(()=>{});await send("Profiler.setSamplingInterval",{interval:1000},s).catch(()=>{});await send("Profiler.start",{},s).catch(()=>{})}
  await send("Target.setAutoAttach",{autoAttach:true,waitForDebuggerOnStart:true,flatten:true},s).catch(()=>{});await send("Runtime.runIfWaitingForDebugger",{},s).catch(()=>{})})()}};
const sleep=(s:number)=>new Promise(r=>setTimeout(r,s*1000));
const context=fresh?(await send("Target.createBrowserContext")).browserContextId:undefined;
const {targetId}=await send("Target.createTarget",{url:"about:blank",...(context?{browserContextId:context}:{})});
const {sessionId:page}=await send("Target.attachToTarget",{targetId,flatten:true});
await send("Page.enable",{},page);await send("Runtime.enable",{},page);
await send("Target.setAutoAttach",{autoAttach:true,waitForDebuggerOnStart:true,flatten:true},page);
await send("Emulation.setDeviceMetricsOverride",{width:1024,height:768,deviceScaleFactor:1,mobile:false},page);
const ev=async(x:string)=>{const r=await send("Runtime.evaluate",{expression:x,returnByValue:true},page);return r.result?.value};
t0=Date.now();await send("Page.navigate",{url},page);
const seen:[number,string][]=[];
while(Date.now()-t0<Number(seconds)*1000){await sleep(0.2);const now=String(await ev(`JSON.stringify({render:(document.body?.innerText.match(/Rendering image|Loading document[^\\n]*/)||[''])[0],layers:(document.querySelector('[data-view-mode="composite"]')?.dataset.layersJson||'').length,editor:/Artifact/.test(document.body?.innerText||'')})`));if(seen.at(-1)?.[1]!==now)seen.push([(Date.now()-t0)/1000,now])}
console.log(seen.map(([t,s])=>t.toFixed(1)+"s "+s).join("\n"));
console.log("workers",JSON.stringify(workers.map(w=>[w.url.slice(-40),w.at])));
let i=0;for(const w of workers){try{const {profile}=await send("Profiler.stop",{},w.s);writeFileSync(`${out}-w${i}.cpuprofile`,JSON.stringify(profile))}catch{}i++}
const shot=async(n:string)=>{const r=await send("Page.captureScreenshot",{format:"jpeg",quality:60},page);writeFileSync(`${out}-${n}.jpg`,Buffer.from(r.data,"base64"))};
for(const type of["mousePressed","mouseReleased"])await send("Input.dispatchMouseEvent",{type,x:908,y:753,button:"left",clickCount:1},page);
await sleep(4);await shot("history");
console.log(String(await ev(`document.body.innerText`)).match(/.*(check-in|edit|version|Stroke|stroke).*/gi)?.slice(0,8).join(" | "));
await send("Target.closeTarget",{targetId});if(context)await send("Target.disposeBrowserContext",{browserContextId:context});process.exit(0);
