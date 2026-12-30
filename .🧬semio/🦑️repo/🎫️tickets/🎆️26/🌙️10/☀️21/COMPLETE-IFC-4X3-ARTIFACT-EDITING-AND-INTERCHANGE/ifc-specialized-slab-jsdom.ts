import assert from "node:assert/strict";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import vector from "./ifc-specialized-slab-cases.json";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),proto=resolve(root,"🧪️prototype");
const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
(win.HTMLDialogElement.prototype as any).showModal=function(){this.open=true;};(win.HTMLDialogElement.prototype as any).close=function(){this.open=false;this.dispatchEvent(new win.Event("close"));};
const get=<T extends HTMLElement>(id:string)=>{const x=win.document.getElementById(id);if(!x)throw Error("missing "+id);return x as T;};
const wait=async(fn:()=>boolean,label:string)=>{const end=Date.now()+30000;while(!fn()){if(Date.now()>end)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try {
 if(process.env.IFC_SPECIALIZED_OVERLAY==="1") (await import("./ifc-specialized-selection-overlay.ts")).register();
 const app=await import(resolve(proto,"app.ts")); const language=get<HTMLSelectElement>("language");language.value="en";language.dispatchEvent(new win.Event("change",{bubbles:true}));app.activateIfcEditor();
 const fixture=await readFile(resolve(root,"🧪️fixtures/official/slab-openings.ifc"),"utf8"),file=get<HTMLInputElement>("file");Object.defineProperty(file,"files",{configurable:true,value:[new File([fixture],"slab.ifc")]});file.dispatchEvent(new win.Event("change",{bubbles:true}));
 const entity=get<HTMLSelectElement>("entity");await wait(()=>[...entity.options].some(o=>o.value===vector.slab),"open"); entity.value=vector.slab;entity.dispatchEvent(new win.Event("change",{bubbles:true}));
 const rows=get("slab-opening-navigation-rows"),row=[...rows.querySelectorAll<HTMLButtonElement>("button")].find(x=>x.dataset.slabOpeningSelect===vector.opening);assert.ok(row,"official opening row");
 const name=get<HTMLTextAreaElement>("name");name.value=vector.draft;name.dispatchEvent(new win.Event("input",{bubbles:true}));row.focus();row.click();
 const dialog=get<HTMLDialogElement>("diagnostic-navigation-confirm");assert.equal(dialog.open,true,"dirty selection asks");assert.equal(entity.value,vector.slab);assert.equal(name.value,vector.draft);assert.equal(row.isConnected,true,"row stays connected while deciding");assert.equal(win.document.activeElement,get("diagnostic-navigation-keep"),"Keep gets focus");
 get<HTMLButtonElement>("diagnostic-navigation-keep").click();assert.equal(entity.value,vector.slab);assert.equal(name.value,vector.draft);assert.equal(win.document.activeElement,row,"Keep returns focus to row");
 row.click();get<HTMLButtonElement>("diagnostic-navigation-discard").click();assert.equal(entity.value,vector.opening);assert.equal(win.document.activeElement,entity);const details=get<HTMLDetailsElement>("opening-authoring");details.open=true;details.dispatchEvent(new win.Event("toggle"));await wait(()=>!!get("slab-opening-preview").querySelector('[data-slab-opening="host"] button'),"host inspection");const host=get("slab-opening-preview").querySelector<HTMLButtonElement>('[data-slab-opening="host"] button')!;name.value=vector.draft;name.dispatchEvent(new win.Event("input",{bubbles:true}));host.focus();host.click();assert.equal(dialog.open,true);assert.equal(entity.value,vector.opening);assert.equal(name.value,vector.draft);assert.equal(win.document.activeElement,get("diagnostic-navigation-keep"));get<HTMLButtonElement>("diagnostic-navigation-keep").click();assert.equal(win.document.activeElement,host);host.click();get<HTMLButtonElement>("diagnostic-navigation-discard").click();assert.equal(entity.value,vector.slab);console.log(JSON.stringify({fixture:"official/slab-openings.ifc",keep:true,discard:true,host:true}));
}finally{dom.window.close();}
