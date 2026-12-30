import type {Browser} from "playwright";
import {join} from "node:path";
import {python} from "./command-python.ts";
import {consoleVerdict,out,runSteps,session,verdicts} from "./journey-kit.ts";
function call(script:string,...args:string[]){const r=Bun.spawnSync([...python,join(import.meta.dir,script),...args],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-2000));return JSON.parse(r.stdout.toString().trimEnd().split("\n").at(-1)!)}
async function run(browser:Browser,locale:"en"|"de"){
 const context=await browser.newContext({locale:locale==="en"?"en-US":"de-DE"});
 await context.addInitScript(()=>{
  Window.prototype.print=function(){throw Error("unexpected native print boundary")};
  const created=new Set<string>(),revoked=new Set<string>(),create=URL.createObjectURL.bind(URL),revoke=URL.revokeObjectURL.bind(URL);
  URL.createObjectURL=(value:Blob|MediaSource)=>{const url=create(value);created.add(url);return url};
  URL.revokeObjectURL=(url:string)=>{revoked.add(url);revoke(url)};
  const original=Document.prototype.createElement;
  Document.prototype.createElement=function(...args:any[]){const node=(original as any).apply(this,args);if(args[0]==="iframe"){node.addEventListener("load",()=>{if(!node.hasAttribute("data-host-print"))return;const frame=node as HTMLIFrameElement,view=frame.contentWindow;if(!view)throw Error("missing print frame");Object.defineProperty(view,"print",{value:()=>{const imgs=[...view.document.querySelectorAll("img")];const old=(window as any).__printWitness;(window as any).__printWitness={calls:(old?.calls??0)+1,count:imgs.length,src:imgs.map(i=>i.src),ready:imgs.every(i=>i.complete&&i.naturalWidth>0&&i.naturalHeight>0),frame,created,revoked}}})},{once:true})}return node} as typeof Document.prototype.createElement;
 });
 const repeat=process.env.PDF_PRINT_FRAME_REPEAT==="1";
 const pane=await session(browser,locale==="en"?"en-US":"de-DE","print-frame-"+locale,undefined,{context});
 const e:any={phase:"fixture",error:"",boundary:"stubbed-host-preparation",opened:false,cleaned:false};
 try{
  const input=join(out,locale+"-print-input.pdf");const initial=call("svg-paced-oracle.py","fixture",input);e.fixture=repeat?call("print-frame-input-check.py",input):initial;
  if(!(await pane.open(input)).notice.startsWith("shell.documentTransfer.file-opened|"))throw Error("open failed");e.opened=true;
  e.phase="print";await pane.act("print-document",{extra:repeat?"2,1,2":""});await pane.page.waitForFunction(()=>Boolean((window as any).__printWitness),null,{timeout:90000});
  const observed=await pane.page.evaluate(async(repeat)=>{
   const w=(window as any).__printWitness;
   if(w.calls!==1||w.count!==(repeat?3:2)||w.src.some((x:string)=>!x.startsWith("blob:"))||repeat&&(!w.ready||new Set(w.src).size!==3||w.src.some((x:string)=>!w.created.has(x)||w.revoked.has(x))))throw Error("unexpected owned print frame");
   const bytes=await Promise.all(w.src.map(async(x:string)=>{const r=await fetch(x);if(!r.ok)throw Error("blob failed");const data=new Uint8Array(await r.arrayBuffer());if(data.length>2000000)throw Error("oversized sheet");let text="";for(let i=0;i<data.length;i+=8192)text+=String.fromCharCode(...data.subarray(i,i+8192));return btoa(text)}));
   w.frame.contentWindow.dispatchEvent(new Event("afterprint"));return {calls:w.calls,count:w.count,owned:true,bytes,cleaned:!w.frame.isConnected,revoked:w.src.every((x:string)=>w.revoked.has(x))};
  },repeat);
  e.calls=observed.calls;e.count=observed.count;e.cleaned=observed.cleaned;e.owned=observed.owned;e.revoked=observed.revoked;const pages=[];
  for(const [i,index] of (repeat?[1,0,1]:[0,1]).entries()){const file=join(out,locale+"-print-"+i+".svg");await Bun.write(file,Buffer.from(observed.bytes[i]!,"base64"));pages.push(call("svg-paced-oracle.py","page"+index,file))}
  if(repeat)e.pages=pages;else{e.page0=pages[0];e.page1=pages[1]}
  e.phase="complete";
 }catch(error){e.error=String(error).slice(0,2000)}finally{verdicts.push({step:locale+": stubbed print host preparation",pass:e.phase==="complete"&&e.error===""&&e.cleaned&&(!repeat||e.revoked),evidence:e});try{consoleVerdict(locale+" print preparation",pane)}finally{await pane.context.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
