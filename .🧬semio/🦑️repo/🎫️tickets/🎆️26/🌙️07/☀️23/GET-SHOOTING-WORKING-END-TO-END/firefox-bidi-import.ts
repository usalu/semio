import {strict as assert} from "node:assert";
import {basename} from "node:path";
import {stat} from "node:fs/promises";
import type {FirefoxBidiV1} from "./firefox-bidi.ts";

export function fileSelectionV1(events:readonly {method:string;params:any}[],context:string,file:string){
 const match=events.find(event=>event.method==="input.fileDialogOpened"&&event.params?.context===context&&event.params?.multiple===false&&typeof event.params?.element?.sharedId==="string"&&event.params.element.sharedId.length>0);
 return match?{context,element:{sharedId:match.params.element.sharedId},files:[file]}:null;
}

async function evaluate(browser:FirefoxBidiV1,context:string,expression:string):Promise<any>{
 const result=await browser.command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});
 if(result.type!=="success"||result.result?.type!=="string")throw Error("Firefox import evaluation failed: "+JSON.stringify(result));
 return JSON.parse(result.result.value);
}
async function click(browser:FirefoxBidiV1,context:string,selector:string,label:string):Promise<void>{
 const deadline=Date.now()+10000;let point:{x:number;y:number}|null=null;
 while(!point&&Date.now()<deadline){
  point=await evaluate(browser,context,`(()=>{const label=${JSON.stringify(label)};const list=[...document.querySelectorAll(${JSON.stringify(selector)})];const matches=list.filter(e=>e.textContent?.trim()===label&&e.getClientRects().length>0);const e=matches.find(e=>!matches.some(child=>child!==e&&e.contains(child)));const r=e?.getBoundingClientRect();return JSON.stringify(r&&r.width>0&&r.height>0?{x:Math.round(r.left+r.width/2),y:Math.round(r.top+r.height/2)}:null)})()`);
  if(!point)await new Promise(resolve=>setTimeout(resolve,100));
 }
 assert(point,`Firefox could not find visible ${label}`);
 await browser.command("input.performActions",{context,actions:[{type:"pointer",id:"shooting-mouse",parameters:{pointerType:"mouse"},actions:[{type:"pointerMove",x:point.x,y:point.y},{type:"pointerDown",button:0},{type:"pointerUp",button:0}]}]});
}

export async function importForestV1(browser:FirefoxBidiV1,context:string,file:string):Promise<void>{
 assert.equal((await stat(file)).size,86112,"Expected the canonical Forest GLB fixture");
 await browser.command("session.subscribe",{events:["input.fileDialogOpened"]});
 const before=await evaluate(browser,context,'JSON.stringify(document.querySelector(".semio-icon-render-host img")?.src??null)');
 assert.equal(typeof before,"string","Initial preview source is unavailable");
 await click(browser,context,'[role="menuitem"]',"File");
 const offset=browser.events.length;
 const action=click(browser,context,"*","Import 3D model…").then(()=>null,error=>error);
 const deadline=Date.now()+10000;let selection:ReturnType<typeof fileSelectionV1>=null;
 while(!selection&&Date.now()<deadline){selection=fileSelectionV1(browser.events.slice(offset),context,file);if(!selection)await new Promise(resolve=>setTimeout(resolve,100))}
 assert(selection,"Firefox did not report the single-file picker element");
 await browser.command("input.setFiles",selection);
 const actionError=await action;if(actionError)throw actionError;
 await click(browser,context,'button,[role="button"]',"Artifact");
 const stem=basename(file).replace(/\.glb$/i,"");const until=Date.now()+60000;let state:any;
 while(Date.now()<until){
  state=await evaluate(browser,context,`(async()=>{const image=document.querySelector(".semio-icon-render-host img");const asset=document.body.innerText.includes(${JSON.stringify(stem)});let decoded=false;if(image instanceof HTMLImageElement&&image.src!==${JSON.stringify(before)}&&image.complete&&image.naturalWidth>0&&image.naturalHeight>0&&image.getClientRects().length>0){try{await image.decode();decoded=true}catch{}}return JSON.stringify({asset,decoded})})()`);
  if(state.asset&&state.decoded)break;
  await new Promise(resolve=>setTimeout(resolve,250));
 }
 assert(state?.asset&&state?.decoded,"Forest asset and changed decoded preview did not become visible: "+JSON.stringify(state));
}
