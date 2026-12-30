import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {JSDOM} from "jsdom";
import {jsdomAssets} from "./ifc-jsdom-assets.ts";
import isolation from "./ifc-isolation-camera-cases.json";
const assets=await jsdomAssets(),dom=new JSDOM(assets.html,{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const name of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","HTMLDialogElement","Element","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,name,{configurable:true,value:(win as any)[name]});
class UnavailableWorker{constructor(){throw Error("Worker unavailable");}}
const original=await readFile(join(import.meta.dirname,"ifc-prism-rotated-storey.ifc"),"utf8");
const fixture=original.replace("#27=IFCDIRECTION((0.,1.,0.));","#27=IFCDIRECTION((1.,1.,0.));");assert.notEqual(fixture,original);
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
Object.defineProperties(globalThis,{Worker:{configurable:true,value:UnavailableWorker},fetch:{configurable:true,value:async()=>new Response(fixture)}});
const get=<T extends HTMLElement>(id:string)=>{const item=win.document.getElementById(id);assert.ok(item,id);return item as T;};
const expires=Date.now()+10000;async function wait(condition:()=>boolean,label:string){while(!condition()){if(Date.now()>expires)throw Error(label+" "+get("status").textContent);await new Promise(resolve=>setTimeout(resolve,5));}}
const change=(element:HTMLInputElement|HTMLSelectElement,value:string,event="change")=>{element.value=value;element.dispatchEvent(new win.Event(event,{bubbles:true}));};
try{
 const entry=await import(assets.entry);change(get<HTMLSelectElement>("language"),"en");entry.activateIfcEditor();
 get<HTMLButtonElement>("sample").click();const select=get<HTMLSelectElement>("entity"),focus=get<HTMLButtonElement>("focus-selection");
 await wait(()=>!!select.querySelector('option[value="21"]')&&!get<HTMLButtonElement>("export").disabled,"model opened");change(select,"21");
 if(process.env.IFC_TEST_ISOLATION_CAMERA==="1"){
  assert.equal(select.value,isolation.entity);
  const rotate=get<HTMLSelectElement>("view-direction"),isolate=get<HTMLButtonElement>("isolate");
  for(const vector of isolation.cases){
   change(rotate,vector.overview);
   assert.equal(rotate.value,vector.overview);
   await wait(()=>!isolate.disabled,"isolation available");
   isolate.click();
   await wait(()=>isolate.getAttribute("aria-pressed")==="true","isolation active");
   assert.equal(rotate.value,vector.overview,"isolation retains the overview direction");
   change(rotate,vector.inside);
   assert.equal(rotate.value,vector.inside);
   isolate.click();
   await wait(()=>isolate.getAttribute("aria-pressed")==="false","isolation closed");
   assert.equal(rotate.value,vector.overview,"exit restores the previous overview");
  }
  console.log(JSON.stringify({retainedDirections:isolation.cases.map(vector=>vector.overview)}));
 }
 const enabled=get<HTMLInputElement>("section-enabled"),axis=get<HTMLSelectElement>("section-axis"),side=get<HTMLSelectElement>("section-side"),offset=get<HTMLInputElement>("section-offset");
 enabled.checked=true;enabled.dispatchEvent(new win.Event("change",{bubbles:true}));change(axis,"x");change(side,"positive");
 const maximum=Number(offset.max);assert.ok(Number.isFinite(maximum));
 change(offset,String(maximum-.1),"input");
 const roundedEndpoint=String(Number(maximum.toPrecision(15)));assert.notEqual(roundedEndpoint,String(maximum));
 change(offset,roundedEndpoint,"input");
 await wait(()=>focus.getAttribute("aria-busy")==="false","tangent scan complete");assert.equal(focus.disabled,true,"tangent edge has no retained faces");
 change(offset,String(maximum-.1),"input");
 const control=get<HTMLButtonElement>("section-focus-control");assert.equal(control.hidden,false);assert.equal(control.textContent,"Cancel calculation");
 control.click();assert.equal(focus.disabled,true);assert.equal(control.textContent,"Retry calculation");
 control.click();await wait(()=>focus.getAttribute("aria-busy")==="false"&&!focus.disabled,"tip scan complete");assert.equal(control.hidden,true);
 enabled.checked=false;enabled.dispatchEvent(new win.Event("change",{bubbles:true}));assert.equal(focus.disabled,false);
 console.log(JSON.stringify({tangentDisabled:true,nearTipEnabled:true,stalePlaneRefused:true,cancelRetry:true,unsectionedEnabled:true}));
}finally{dom.window.close();}
