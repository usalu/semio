import { open, sleep } from "./lib.mjs";
import { execSync } from "node:child_process";
import { writeFileSync } from "node:fs";
const [profile,url="http://127.0.0.1:8788/",boxes="6",trace="",out="m"]=process.argv.slice(2);
execSync(`rm -rf run-profile; cp -cR ${profile} run-profile`);
const init=()=>{
  window.__log=[];window.__on=false;
  const L=(...e)=>{if(window.__on)window.__log.push([performance.now(),...e]);};
  const size=(v,d=0)=>{if(typeof v==="string")return v.length;if(ArrayBuffer.isView(v)||v instanceof ArrayBuffer)return v.byteLength;if(v===null||typeof v!=="object"||d>12)return 8;let n=0;for(const k in v)n+=size(v[k],d+1);return n;};
  const words=(v,d=0,out=[])=>{if(out.length>14||d>8)return out;if(ArrayBuffer.isView(v)||Array.isArray(v)&&typeof v[0]==="number"){const u=ArrayBuffer.isView(v)?new Uint8Array(v.buffer,v.byteOffset,v.byteLength):Uint8Array.from(v);const t=new TextDecoder("latin1").decode(u.subarray(0,600));for(const w of t.match(/[A-Za-z][A-Za-z0-9._:/-]{5,60}/g)??[])if(out.length<=14&&!out.includes(w))out.push(w);}else if(typeof v==="string"){if(v.length>2&&v.length<60&&!out.includes(v))out.push(v);}else if(v&&typeof v==="object")for(const k in v)words(v[k],d+1,out);return out;};
  const wrap=W=>class extends W{constructor(u,o){super(u,o);this.__n=String(u).split("/").pop().slice(0,30);
    this.addEventListener("message",e=>{if(!window.__on)return;const d=e.data;if(d?.wire){const h=words(d.wire).join(" ");if(/documentArchiveHeld/.test(h)){performance.mark("held");L("held");}else if(/persist|saved|pendingMutations/i.test(h))L("status",h.slice(0,80));}if(d?.kind==="result"){const v=d.value??{};L("in",this.__n,d.requestId,v.status?.tag,size(v.uiPatches),size(v.effects),words(v.uiPatches).slice(0,6).join(" "),Object.values(v.effects??{}).map(x=>x.kind??x.tag).join(","),Object.values(v.effects??{}).map(x=>size(x)>300?"{"+size(x)+":"+words(x).slice(0,10).join(" ")+"}":words(x).slice(0,3).join(" ")).join(";").slice(0,400));}});}
    postMessage(m,t){if(window.__on&&m?.kind==="turn")L("out",this.__n,m.requestId,Object.values(m.events??{}).map(x=>x.kind).join(",")||(m.commandPage?"command":"continue"),size(m),words([m.events,m.commandPage?.page??m.commandPage]).join(" ").slice(0,200));else if(window.__on){const w0=m?.wire?words(m.wire).join(" "):"";if(/localDocumentArchiveCapture/.test(w0))performance.mark("cap");else if(/localDocumentArchive/.test(w0))performance.mark("arch");L("post",this.__n,m?.kind??(m?.wire?"wire"+m.wire.byteLength:"?"),m?.wire?words(m.wire).slice(0,6).join(" "):"");}return super.postMessage(m,t);}};
  window.Worker=wrap(window.Worker);
  addEventListener("pointerup",e=>L("up",e.timeStamp),true);
  addEventListener("keydown",e=>L("key",e.key,e.timeStamp),true);
  for(const name of ["parse","stringify"]){const f=JSON[name];JSON[name]=function(...a){const s=performance.now();const r=f.apply(this,a);const len=(name==="parse"?a[0]:r)?.length??0;if(len>5000)L(name,len,performance.now()-s);return r;};}
  for(const n of ["bufferData","bufferSubData"]){const f=WebGL2RenderingContext.prototype[n];WebGL2RenderingContext.prototype[n]=function(...a){const d=n==="bufferData"?a[1]:a[2];const s=performance.now();f.apply(this,a);L("gpu",d?.byteLength??0,performance.now()-s);};}
  new PerformanceObserver(l=>{for(const e of l.getEntries())if(window.__on)window.__log.push([e.startTime,"long",e.duration]);}).observe({type:"longtask"});
  new PerformanceObserver(l=>{for(const e of l.getEntries())if(window.__on&&e.name.startsWith("semio.hop."))window.__log.push([e.startTime,"hop",e.name.slice(10),e.duration,JSON.stringify(e.detail??{}).slice(0,160)]);}).observe({type:"measure"});
  let seen=-1;
  new MutationObserver(ms=>{for(const m of ms){if(m.attributeName!=="data-instances-json"||!m.target.closest("#cad-play-shape"))continue;const n=JSON.parse(m.target.dataset.instancesJson??"[]").length;if(n!==seen){seen=n;L("objects",n);requestAnimationFrame(()=>{L("frame",n);setTimeout(()=>L("painted",n),0);});}}}).observe(document,{subtree:true,attributes:true,attributeFilter:["data-instances-json"]});
};
const s=await open("./run-profile",url,init);
const loadAt=Date.now();
let n=await s.count(); for(;;){await sleep(5000);const m=await s.count();if(m===n&&m>15)break;n=m;if(Date.now()-loadAt>200000)break;}
await sleep(5000);
const cdp=await s.context.newCDPSession(s.page);
console.log("objects",n,"open ms",loadAt-s.start);
const results={objects:n,boxes:[],undo:[],redo:[]};
const press=async(a,b,rest)=>{await s.page.mouse.move(a,b);await sleep(rest);await s.page.mouse.down();await sleep(20);await s.page.mouse.up();await sleep(rest);};
const begin=()=>s.page.evaluate(()=>{window.__log=[];window.__on=true;});
const end=()=>s.page.evaluate(()=>{window.__on=false;return window.__log;});
const tracing=[];
cdp.on("Tracing.dataCollected",e=>tracing.push(...e.value));
for(let k=0;k<Number(boxes);k++){
  const x=40+(k%6)*95,y=365+(k%2)*25, gap=k<Number(boxes)/2?600:20;
  await s.page.keyboard.press("Shift+B");await sleep(gap===20?40:800);
  await press(x,y,gap);await press(x+80,y+30,gap);
  await s.page.mouse.move(x+80,y-40);await sleep(gap===20?20:600);
  const traced=trace&&k===0;
  if(traced)await cdp.send("Tracing.start",{traceConfig:{includedCategories:["blink.user_timing","devtools.timeline","disabled-by-default-v8.cpu_profiler","toplevel","v8.execute"]},transferMode:"ReportEvents"});
  await begin();
  await s.page.mouse.down();await sleep(20);await s.page.mouse.up();
  await s.until(c=>c>n,15000);await sleep(1500);
  const lost=await s.count()===n;const said=lost?await s.page.evaluate(()=>[...document.querySelectorAll("[role=status],[role=alert]")].map(e=>e.textContent).filter(Boolean).join(" | ").slice(0,400)+" / step: "+(document.querySelector("#cad-play-shape [data-slot='window-tool-step-text']")?.innerText??"-")):"";if(lost){console.log("box",k,"no object:",said);await s.page.screenshot({path:out+"-lost"+k+".png"});for(let j=0;j<3;j++)await s.page.keyboard.press("Escape");}
  results.boxes.push({gap,log:await end()});
  if(traced){const done=new Promise(r=>cdp.once("Tracing.tracingComplete",r));await cdp.send("Tracing.end");await done;writeFileSync(out+"-trace.json",JSON.stringify(tracing));}
  n=await s.count();await sleep(600);
}
for(let k=0;k<Number(process.env.UNDOS??3);k++){
  for(const [key,list,d] of [["Meta+z",results.undo,-1],["Meta+Shift+z",results.redo,1]]){
    await begin();await s.page.keyboard.press(key);await s.until(c=>c===n+d,15000);await sleep(1500);list.push({log:await end()});n+=d;await sleep(400);
  }
}
writeFileSync(out+".json",JSON.stringify(results));
await s.context.close();
