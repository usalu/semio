import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const composed=await import("./ifc-earlier-property-edit-compose.ts");composed.register();
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const pause=()=>new Promise(r=>setTimeout(r,5));
test("mounted edit preflights and records one accepted command with exact undo and redo",async()=>{
 const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window,g=globalThis as any;
 for(const key of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(g,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
 Object.assign(g,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
 win.HTMLDialogElement.prototype.showModal=function(){this.open=true;};win.HTMLDialogElement.prototype.close=function(){this.open=false;};
 const oldPost=g.postMessage,oldOn=g.onmessage;let current:any,download:Blob|undefined;
 g.postMessage=(data:unknown)=>current?.onmessage?.({data});await import(resolve(proto,"edition-worker.ts"));const handle=g.onmessage;
 class FakeWorker{
  onmessage:any=null;onerror:any=null;onmessageerror:any=null;
  postMessage(data:any){
   if(data.kind==="detect-ready"){queueMicrotask(()=>this.onmessage?.({data:{kind:"detect-ready"}}));return;}
   if(data.kind==="detect"){void data.source.text().then((text:string)=>this.onmessage?.({data:{kind:"detected",edition:text.includes("IFC2X3")?"IFC2X3":"IFC4"}}));return;}
   queueMicrotask(()=>{current=this;void handle({data});});
  }
  terminate(){}
 }
 Object.defineProperty(g,"Worker",{configurable:true,writable:true,value:FakeWorker});
 URL.createObjectURL=(blob:Blob)=>{download=blob;return "blob:test";};URL.revokeObjectURL=()=>{};win.HTMLAnchorElement.prototype.click=function(){};
 const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);if(!e)throw Error(id);return e as T};
 const wait=async(f:()=>boolean,label:string)=>{for(let i=0;i<500;i++){if(f())return;await pause();}throw Error("timeout "+label+" "+get("status").textContent+" property="+get("property-status").textContent);};
 const change=(e:HTMLSelectElement,value:string)=>{e.value=value;e.dispatchEvent(new win.Event("change",{bubbles:true}));};
 const exported=async()=>{download=undefined;const b=get<HTMLButtonElement>("export");await wait(()=>!b.disabled,"export ready");b.click();await wait(()=>!!download,"export");const text=await download!.text();await wait(()=>!b.disabled,"export settled");return text;};
 try{
  change(get<HTMLSelectElement>("language"),"en");(await import(resolve(proto,"app.ts"))).activateIfcEditor();
  for(const edition of ["IFC4","IFC2X3"] as const){
   const original=await makeFixture(edition),product=edition==="IFC4"?"30":"17",file=get<HTMLInputElement>("file");
   Object.defineProperty(file,"files",{configurable:true,value:[new File([original],edition+".ifc")]});file.dispatchEvent(new win.Event("change",{bubbles:true}));
   if(edition==="IFC2X3")get<HTMLButtonElement>("replace-model-confirm").click();
   const entity=get<HTMLSelectElement>("entity");await wait(()=>[...entity.options].some(o=>o.value===product)&&!file.disabled,"open "+edition);
   change(entity,product);get<HTMLButtonElement>("inspect-properties").click();
   await wait(()=>!!get<HTMLSelectElement>("property-selector").options.length,"query");
   const apply=get<HTMLButtonElement>("property-apply");expect(apply.disabled).toBe(true);
   get<HTMLButtonElement>("earlier-property-check").click();await wait(()=>!apply.disabled,"eligibility");
   const value=get<HTMLTextAreaElement>("property-value");value.value="Changed";value.dispatchEvent(new win.Event("input",{bubbles:true}));apply.click();
   const undo=get<HTMLButtonElement>("undo"),redo=get<HTMLButtonElement>("redo");await wait(()=>!undo.disabled,"accepted");
   const expected=original.replace("IFCLABEL('Reference A')","IFCLABEL('Changed')");expect(await exported()).toBe(expected);expect(entity.value).toBe(product);
   get<HTMLButtonElement>("inspect-properties").click();await wait(()=>!!get<HTMLSelectElement>("property-selector").options.length,"query edited");expect(value.value).toBe("Changed");
   undo.click();await wait(()=>!redo.disabled,"undo");expect(get<HTMLSelectElement>("property-selector").options.length).toBe(0);expect(await exported()).toBe(original);
   get<HTMLButtonElement>("inspect-properties").click();await wait(()=>!!get<HTMLSelectElement>("property-selector").options.length,"query undo");expect(value.value).toBe("Reference A");
   redo.click();await wait(()=>redo.disabled&&!undo.disabled,"redo");expect(get<HTMLSelectElement>("property-selector").options.length).toBe(0);expect(await exported()).toBe(expected);expect(entity.value).toBe(product);
   get<HTMLButtonElement>("inspect-properties").click();await wait(()=>!!get<HTMLSelectElement>("property-selector").options.length,"query redo");expect(value.value).toBe("Changed");
   if(edition==="IFC4"){undo.click();await wait(()=>!redo.disabled,"restore before replacement");}
  }
 }finally{g.postMessage=oldPost;g.onmessage=oldOn;dom.window.close();}
},20000);
