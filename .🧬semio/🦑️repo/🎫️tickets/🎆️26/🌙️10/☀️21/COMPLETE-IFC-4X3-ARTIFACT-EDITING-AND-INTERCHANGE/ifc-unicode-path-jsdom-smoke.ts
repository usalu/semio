import assert from "node:assert/strict";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve,join } from "node:path";
import { JSDOM } from "jsdom";

const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const capture=join(import.meta.dirname,"🗑️generated/ifc-zip-unicode-path-r2");
const oracle=JSON.parse(await readFile(join(capture,"unicode-path-oracle.json"),"utf8"));
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const assets=await jsdomAssets();
const dom=new JSDOM(assets.html,{url:"http://localhost/",pretendToBeVisual:true});
const win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"]) Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
let exported:Blob|undefined;
URL.createObjectURL=(blob:Blob)=>{exported=blob;return "blob:jsdom-proof"};URL.revokeObjectURL=()=>{};win.HTMLAnchorElement.prototype.click=function(){};
const controller=new AbortController(),timeout=setTimeout(()=>controller.abort("watchdog"),8000);
const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);if(!e)throw Error("missing #"+id);return e as T};
const wait=async(test:()=>boolean,label:string)=>{while(!test()){if(controller.signal.aborted)throw Error("timeout: "+label+"; status="+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
const change=(e:HTMLSelectElement,value:string)=>{e.value=value;e.dispatchEvent(new win.Event("change",{bubbles:true}));};
try {
 const entry=await import(assets.entry);change(get<HTMLSelectElement>("language"),"en");entry.activateIfcEditor();
 const file=get<HTMLInputElement>("file"),button=get<HTMLButtonElement>("export"),entity=get<HTMLSelectElement>("entity");
 const upload=async(id:string)=>{const bytes=await readFile(join(capture,id+".ifczip"));const row=oracle.cases.find((value:any)=>value.id===id);assert.equal(sha(bytes),row.archiveSha256);Object.defineProperty(file,"files",{configurable:true,value:[new File([bytes],id+".ifczip",{type:"application/zip"})]});file.dispatchEvent(new win.Event("change",{bubbles:true}));};
 const download=async()=>{await wait(()=>!button.disabled,"export ready");exported=undefined;button.click();await wait(()=>!!exported,"export");const bytes=new Uint8Array(await exported!.arrayBuffer());await wait(()=>!button.disabled,"export settled");return bytes;};
 await upload("central-ascii");await wait(()=>get("document-filename").textContent?.includes("élément.ifc")===true,"unicode import");await wait(()=>!button.disabled,"open settled");change(entity,"16");assert.equal(get<HTMLInputElement>("name").value,"Demo Wall");
 const original=await download();assert.equal(sha(original),oracle.sourceSha256);
 await upload("conflicting-alternates");await wait(()=>get("status").textContent?.startsWith("Could not open IFCZIP")===true,"refusal");await wait(()=>!button.disabled,"refusal settled");assert.equal(entity.value,"16");assert.equal(get<HTMLInputElement>("name").value,"Demo Wall");assert.ok(get("document-filename").textContent?.includes("élément.ifc"));assert.deepEqual(await download(),original);
 await assets.verify();
 console.log(JSON.stringify({unicode:"élément.ifc",sourceSha256:sha(original),refused:true,retained:true}));
} finally {clearTimeout(timeout);dom.window.close();}
