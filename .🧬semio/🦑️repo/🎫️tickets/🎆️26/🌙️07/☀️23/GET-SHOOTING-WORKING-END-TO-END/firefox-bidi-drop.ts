import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {basename} from "node:path";
import {readFile} from "node:fs/promises";
import {withStockFirefoxBidiV1,type FirefoxBidiV1} from "./firefox-bidi.ts";

const [url,file,...extra]=process.argv.slice(2);
if(!url||!file||extra.length)throw Error("Usage: firefox-bidi-drop.ts <loopback-site-url> <forest.glb>");
const target=new URL(url);
if(target.protocol!=="http:"||!["127.0.0.1","localhost","[::1]"].includes(target.hostname))throw Error("Loopback HTTP site required");
const bytes=await readFile(file),hash="3e7a899f252df311a7f0423f86c1628500f1237f5b63c800564137abe29a9ea2";
assert.equal(bytes.length,86112);
assert.equal(createHash("sha256").update(bytes).digest("hex"),hash);

async function evaluate(browser:FirefoxBidiV1,context:string,expression:string):Promise<any>{
 const result=await browser.command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});
 if(result.type!=="success"||result.result?.type!=="string")throw Error("Firefox evaluation failed: "+JSON.stringify(result));
 return JSON.parse(result.result.value);
}
async function until<T>(label:string,read:()=>Promise<T>,accept:(value:T)=>boolean,timeout=120000):Promise<T>{
 const deadline=Date.now()+timeout;let value:T;
 do{value=await read();if(accept(value))return value;await new Promise(resolve=>setTimeout(resolve,250))}while(Date.now()<deadline);
 throw Error(label+": "+JSON.stringify(value));
}

await withStockFirefoxBidiV1(async browser=>{
 await browser.command("session.subscribe",{events:["log.entryAdded"]});
 await browser.command("script.addPreloadScript",{functionDeclaration:`()=>{const create=URL.createObjectURL;window.__dropSvg=[];window.__captureDropSvg=false;URL.createObjectURL=function(value){if(window.__captureDropSvg&&value instanceof Blob)window.__dropSvg.push(value.text());return create.call(this,value)}}`});
 const tree=await browser.command("browsingContext.getTree",{}),context=tree.contexts[0].context;
 await browser.command("browsingContext.navigate",{context,url:target.href,wait:"interactive"});
 const preview=()=>evaluate(browser,context,`(async()=>{const image=document.querySelector(".semio-icon-render-host img");let decoded=false;if(image instanceof HTMLImageElement&&image.complete&&image.naturalWidth&&image.getClientRects().length){try{await image.decode();decoded=true}catch{}}return JSON.stringify({ready:document.documentElement.hasAttribute("data-semio-os-ready"),fault:document.documentElement.getAttribute("data-semio-os-error"),decoded,src:image?.src??null})})()`);
 const initial=await until("Initial preview unavailable",preview,value=>value.ready&&value.decoded);
 assert.equal(initial.fault,null);
 await evaluate(browser,context,`(()=>{[...document.querySelectorAll("button")].find(e=>e.textContent?.trim()==="Skip"&&e.getClientRects().length)?.click();return "null"})()`);
 const exportSvg=async()=>{
  const count=await evaluate(browser,context,`(()=>{window.__captureDropSvg=true;return JSON.stringify(window.__dropSvg.length)})()`);
  const opened=await evaluate(browser,context,`(()=>{const e=[...document.querySelectorAll('[role="menuitem"]')].find(e=>e.textContent?.trim()==="File"&&e.getClientRects().length);e?.click();return JSON.stringify(!!e)})()`);
  assert(opened,"File menu unavailable");
  await until("Export Active Shot unavailable",()=>evaluate(browser,context,`(()=>{const e=[...document.querySelectorAll("*")].find(e=>e.textContent?.trim()==="Export Active Shot"&&e.getClientRects().length&&e.children.length===0);e?.click();return JSON.stringify(!!e)})()`),Boolean,10000);
  return until("SVG export unavailable",()=>evaluate(browser,context,`(async()=>{for(const p of window.__dropSvg.slice(${count})){const text=await p;if(!text.includes("<svg"))continue;window.__captureDropSvg=false;const doc=new DOMParser().parseFromString(text,"image/svg+xml"),attrs=["d","points","x","y","x1","y1","x2","y2","cx","cy","r","rx","ry","width","height","transform"];return JSON.stringify({root:doc.documentElement.localName,error:!!doc.querySelector("parsererror"),geometry:[...doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect")].map(n=>[n.localName,...attrs.map(a=>n.getAttribute(a))])})}return "null"})()`),value=>!!value,30000);
 };
 const before=await exportSvg();assert.equal(before.root,"svg");assert(!before.error&&before.geometry.length);
 const result=await browser.command("script.callFunction",{target:{context},awaitPromise:true,resultOwnership:"none",arguments:[{type:"string",value:bytes.toString("base64")},{type:"string",value:basename(file)}],functionDeclaration:`async(encoded,name)=>{const raw=atob(encoded),bytes=Uint8Array.from(raw,c=>c.charCodeAt(0)),digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),b=>b.toString(16).padStart(2,"0")).join("");const target=[...document.querySelectorAll('[data-slot="window"][id]')].find(e=>e.getClientRects().length);if(!target)throw Error("Visible identified app window unavailable");const file=new File([bytes],name,{type:"model/gltf-binary"}),transfer=new DataTransfer();transfer.items.add(file);const event=new DragEvent("drop",{bubbles:true,cancelable:true,dataTransfer:transfer});target.dispatchEvent(event);return JSON.stringify({length:file.size,digest,target:target.id,files:transfer.files.length,types:[...transfer.types]})}`});
 if(result.type!=="success"||result.result?.type!=="string")throw Error("Drop dispatch failed: "+JSON.stringify(result));
 const drop=JSON.parse(result.result.value);assert.equal(drop.length,bytes.length);assert.equal(drop.digest,hash);assert.equal(drop.files,1);assert(drop.types.includes("Files"));
 await evaluate(browser,context,`(()=>{const open=[...document.querySelectorAll('[role="treeitem"]')].some(e=>e.getClientRects().length&&(e.getAttribute("aria-label")??e.textContent??"").trim().startsWith("Duplicate"));const e=document.getElementById("framework.panel.artifact");if(!open&&e&&e.getClientRects().length)e.click();return "null"})()`);
 const stem=basename(file).replace(/\.glb$/i,"");
 const after=await until("Imported asset and changed decoded preview unavailable",()=>evaluate(browser,context,`(async()=>{const image=document.querySelector(".semio-icon-render-host img");let decoded=false;if(image instanceof HTMLImageElement&&image.src!==${JSON.stringify(initial.src)}&&image.complete&&image.naturalWidth&&image.getClientRects().length){try{await image.decode();decoded=true}catch{}}return JSON.stringify({asset:document.body.innerText.includes(${JSON.stringify(stem)}),decoded})})()`),value=>value.asset&&value.decoded,60000);
 const svg=await exportSvg();assert.equal(svg.root,"svg");assert(!svg.error&&svg.geometry.length);assert.notDeepEqual(svg.geometry,before.geometry,"Imported SVG geometry did not change");
 const errors=browser.events.filter(event=>event.method==="log.entryAdded"&&event.params?.type==="javascript"&&event.params?.level==="error");assert.deepEqual(errors,[]);
 console.log(JSON.stringify({browser:"stock-firefox-bidi",scope:"synthetic DOM drop app compatibility",drop,asset:after.asset,decodedPreview:after.decoded,svgGeometry:svg.geometry.length}));
});
