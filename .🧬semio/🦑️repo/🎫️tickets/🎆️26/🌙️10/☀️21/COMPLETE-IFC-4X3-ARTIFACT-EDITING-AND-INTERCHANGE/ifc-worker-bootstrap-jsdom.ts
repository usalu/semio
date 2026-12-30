import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";
const assets=await jsdomAssets(),dom=new JSDOM(assets.html,{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
const prior=globalThis.Worker;class UnavailableWorker{constructor(){throw Error("blocked startup");}}Object.defineProperty(globalThis,"Worker",{configurable:true,value:UnavailableWorker});
let exported:Blob|undefined;URL.createObjectURL=(blob:Blob)=>{exported=blob;return "blob:proof";};URL.revokeObjectURL=()=>{};win.HTMLAnchorElement.prototype.click=function(){};
const controller=new AbortController(),timeout=setTimeout(()=>controller.abort("watchdog"),10000);
const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);if(!e)throw Error(id);return e as T;};
const wait=async(f:()=>boolean,label:string)=>{while(!f()){if(controller.signal.aborted)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try{
 const entry=await import(assets.entry),language=get<HTMLSelectElement>("language");language.value="en";language.dispatchEvent(new win.Event("change",{bubbles:true}));entry.activateIfcEditor();
 const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),data=await readFile(resolve(proto,"../📚️examples/🎬️demo/🏗️.ifc")),input=get<HTMLInputElement>("file"),exportButton=get<HTMLButtonElement>("export");
 const load=(file:File)=>{Object.defineProperty(input,"files",{configurable:true,value:[file]});input.dispatchEvent(new win.Event("change",{bubbles:true}));};
 const download=async()=>{await wait(()=>!exportButton.disabled,"export ready");exported=undefined;exportButton.click();await wait(()=>!!exported,"export");const bytes=Buffer.from(await exported!.arrayBuffer());await wait(()=>!exportButton.disabled,"export settled");return bytes;};
 load(new File([data],"fallback.ifc"));await wait(()=>!exportButton.disabled,"4x3 fallback");const output=await download();assert.deepEqual(output,data);await writeFile(resolve(import.meta.dirname,"🗑️generated/ifc-worker-fallback-export.ifc"),output);
 const earlier=data.toString().replace("IFC4X3_ADD2","IFC4");assert.notEqual(earlier,data.toString());load(new File([earlier],"earlier.ifc"));await wait(()=>get("status").textContent?.includes("worker is unavailable")===true,"earlier refusal");assert.deepEqual(await download(),data);
 const invalid=new File([data,Uint8Array.of(255)],"invalid.ifc");load(invalid);await wait(()=>get("status").textContent?.includes("invalid UTF-8")===true,"late invalid utf8");assert.deepEqual(await download(),data);
 console.log(JSON.stringify({actualAppFallback:true,exactExport:true,earlierRefused:true,lateUtf8Refused:true,previousModelRetained:true}));
}finally{clearTimeout(timeout);Object.defineProperty(globalThis,"Worker",{configurable:true,value:prior});dom.window.close();}
