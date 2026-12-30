import {strict as assert} from "node:assert";
import {basename} from "node:path";
import {stat,readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import type {FirefoxBidiV1} from "./firefox-bidi.ts";

export function fileSelectionV1(events:readonly {method:string;params:any}[],context:string,file:string){
 const match=events.find(event=>event.method==="input.fileDialogOpened"&&event.params?.context===context&&event.params?.multiple===false&&typeof event.params?.element?.sharedId==="string"&&event.params.element.sharedId.length>0);
 return match?{context,element:{sharedId:match.params.element.sharedId},files:[file]}:null;
}

export function hasExactAppReadV1(events:readonly {kind:string;detail?:any}[],name:string,bytes:number,sha256:string):boolean{
 const change=events.findIndex(event=>event.kind==="captured-picker-change"&&Array.isArray(event.detail)&&event.detail.length===1&&event.detail[0]?.name===name&&event.detail[0]?.size===bytes);
 return change>=0&&events.slice(change+1).some(event=>(event.kind==="file-array-buffer-sha256"||event.kind==="reader-array-buffer-sha256")&&(event.detail?.name===undefined||event.detail.name===name)&&event.detail?.bytes===bytes&&event.detail.sha256===sha256);
}

async function evaluate(browser:FirefoxBidiV1,context:string,expression:string):Promise<any>{
 const result=await browser.command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});
 if(result.type!=="success"||result.result?.type!=="string")throw Error("Firefox import evaluation failed: "+JSON.stringify(result));
 return JSON.parse(result.result.value);
}
async function visible(browser:FirefoxBidiV1,context:string,selector:string,label?:string){
 return evaluate(browser,context,`(()=>{const label=${JSON.stringify(label??null)};const node=[...document.querySelectorAll(${JSON.stringify(selector)})].find(e=>e.getClientRects().length>0&&(label===null||[e.getAttribute("aria-label"),e.textContent].some(name=>name?.trim().startsWith(label))));if(!node)return "null";node.scrollIntoView({block:"nearest",inline:"nearest"});const bounds=node.getBoundingClientRect();return JSON.stringify({x:Math.round(bounds.left+bounds.width/2),y:Math.round(bounds.top+bounds.height/2)})})()`);
}

async function click(browser:FirefoxBidiV1,context:string,selector:string,label?:string):Promise<void>{
 const deadline=Date.now()+10000;let point:{x:number;y:number}|null=null;
 while(!point&&Date.now()<deadline){
  point=await visible(browser,context,selector,label);
  if(!point)await new Promise(resolve=>setTimeout(resolve,100));
 }
 assert(point,`Firefox could not find visible ${label??selector}`);
 await browser.command("input.performActions",{context,actions:[{type:"pointer",id:"shooting-mouse",parameters:{pointerType:"mouse"},actions:[{type:"pointerMove",x:point.x,y:point.y},{type:"pointerDown",button:0},{type:"pointerUp",button:0}]}]});
}

export async function importForestV1(browser:FirefoxBidiV1,context:string,file:string,useNativePicker:boolean|"intercept"=false):Promise<void>{
 assert.equal((await stat(file)).size,86112,"Expected the canonical Forest GLB fixture");
 if(useNativePicker===false)await browser.command("session.subscribe",{events:["input.fileDialogOpened"]});
 const before=await evaluate(browser,context,'JSON.stringify(document.querySelector(".semio-icon-render-host img")?.src??null)');
 assert.equal(typeof before,"string","Initial preview source is unavailable");
 const rows='[role="treeitem"]', importLabel="Import 3D model…";
 if(!await visible(browser,context,rows,importLabel))
  await click(browser,context,'[id="framework.panel.catalogue"]');
 const offset=browser.events.length;
 const pick=async (wait:number)=>{
  const deadline=Date.now()+wait;
  let selection:ReturnType<typeof fileSelectionV1>=null;
  while(!selection&&Date.now()<deadline){
   selection=fileSelectionV1(browser.events.slice(offset),context,file);
   if(!selection)await new Promise(resolve=>setTimeout(resolve,50));
  }
  return selection;
 };
 if(useNativePicker==="intercept"){
  await evaluate(browser,context,`(()=>{if(!Array.isArray(window.__semioImportDiagnostics))throw Error("Firefox import observer missing");window.__semioImportDiagnostics.length=0;return JSON.stringify(true)})()`);
  await evaluate(browser,context,`(()=>{const original=HTMLInputElement.prototype.click;HTMLInputElement.prototype.click=function(){if(this.type!=="file")return original.call(this);HTMLInputElement.prototype.click=original;this.dataset.semioBidiPicker="true";this.addEventListener("change",()=>window.__semioImportDiagnostics.push({kind:"captured-picker-change",detail:[...(this.files??[])].map(file=>({name:file.name,size:file.size}))}));this.addEventListener("cancel",()=>window.__semioImportDiagnostics.push({kind:"captured-picker-cancel",detail:null}));this.hidden=true;document.body.appendChild(this)};return JSON.stringify(true)})()`);
  await click(browser,context,rows,importLabel);
  let result:any;
  const deadline=Date.now()+10000;
  do{
   result=await browser.command("script.evaluate",{expression:'document.querySelector("input[data-semio-bidi-picker]")',target:{context},awaitPromise:false,resultOwnership:"none"});
   if(result.result?.sharedId)break;
   await new Promise(resolve=>setTimeout(resolve,50));
  }while(Date.now()<deadline);
  assert.equal(result.type,"success","Firefox could not inspect the captured input");
  const sharedId=result.result?.sharedId;
  assert.equal(typeof sharedId,"string","Firefox did not provide the captured input reference");
  await browser.command("input.setFiles",{context,element:{sharedId},files:[file]});
 }else if(useNativePicker){
  console.log("Firefox native picker fixture: "+file);
  await click(browser,context,rows,importLabel);
 }else{
  await click(browser,context,rows,importLabel);
  let selection=await pick(750);
  if(!selection){
   await click(browser,context,rows,importLabel);
   selection=await pick(10000);
  }
  assert(selection,"Firefox did not report the single-file picker element");
  await browser.command("input.setFiles",selection);
 }
 const readingDeadline=Date.now()+(useNativePicker===true?120000:15000);
 const expectedHash=useNativePicker==="intercept"?createHash("sha256").update(await readFile(file)).digest("hex"):null;
 let read=false;
 while(Date.now()<readingDeadline){
  read=await evaluate(browser,context,expectedHash?`JSON.stringify((${hasExactAppReadV1.toString()})(window.__semioImportDiagnostics??[],${JSON.stringify(basename(file))},86112,${JSON.stringify(expectedHash)}))`:`JSON.stringify(window.__semioImportDiagnostics?.some(event=>event.kind===\"file-array-buffer-load\"&&event.detail?.name===${JSON.stringify(basename(file))})??false)`);
  if(read)break;
  await new Promise(resolve=>setTimeout(resolve,100));
 }
 if(useNativePicker==="intercept"){
  if(!read){
   const evidence=await evaluate(browser,context,`(()=>JSON.stringify({events:window.__semioImportDiagnostics??null,inputs:[...document.querySelectorAll("input[data-semio-bidi-picker]")].map(input=>({connected:input.isConnected,files:[...(input.files??[])].map(file=>({name:file.name,size:file.size}))}))}))()`);
   const errors=browser.events.filter(event=>event.method==="log.entryAdded"&&event.params?.level==="error").slice(-8).map(event=>event.params?.text);
   assert.fail("The app did not read the exact Forest fixture: "+JSON.stringify({expectedHash,evidence,errors}));
  }
  const picker=await evaluate(browser,context,`JSON.stringify(window.__semioImportDiagnostics?.filter(event=>event.kind==="captured-picker-change"||event.kind==="captured-picker-cancel")??[])`);
  assert.deepEqual(picker,[{kind:"captured-picker-change",detail:[{name:basename(file),size:86112}]}],"Expected one change and no cancel for the captured input");
 }
 if(!await visible(browser,context,rows,"Duplicate"))
  await click(browser,context,'[id="framework.panel.artifact"]');
 const stem=basename(file).replace(/\.glb$/i,"");const until=Date.now()+60000;let state:any;
 while(Date.now()<until){
  state=await evaluate(browser,context,`(async()=>{const image=document.querySelector(".semio-icon-render-host img");const asset=document.body.innerText.includes(${JSON.stringify(stem)});let decoded=false;if(image instanceof HTMLImageElement&&image.src!==${JSON.stringify(before)}&&image.complete&&image.naturalWidth>0&&image.naturalHeight>0&&image.getClientRects().length>0){try{await image.decode();decoded=true}catch{}}return JSON.stringify({asset,decoded})})()`);
  if(state.asset&&state.decoded)break;
  await new Promise(resolve=>setTimeout(resolve,250));
 }
 if(!state?.asset||!state?.decoded){
  const final=await evaluate(browser,context,`(()=>JSON.stringify({
   visibleText:document.body.innerText.slice(0,2500),
   diagnostics:window.__semioImportDiagnostics?.slice(-14),
   treeItems:[...document.querySelectorAll('[role="treeitem"]')].filter(e=>e.getClientRects().length).slice(0,16).map(e=>({label:e.getAttribute("aria-label"),text:e.textContent?.trim().slice(0,140)})),
   fileInputs:[...document.querySelectorAll('input[type="file"]')].map(e=>({accept:e.accept,files:[...e.files].map(f=>f.name)})),
   notices:[...document.querySelectorAll('[role="alert"],[role="status"]')].map(e=>e.textContent?.trim()).filter(Boolean).slice(0,10)
  }))()`);
  const errors=browser.events.filter(event=>event.method==="log.entryAdded"&&event.params?.level==="error").slice(-8).map(event=>event.params?.text);
  assert.fail("Forest asset and changed decoded preview did not become visible: "+JSON.stringify({state,final,errors}));
 }
}
