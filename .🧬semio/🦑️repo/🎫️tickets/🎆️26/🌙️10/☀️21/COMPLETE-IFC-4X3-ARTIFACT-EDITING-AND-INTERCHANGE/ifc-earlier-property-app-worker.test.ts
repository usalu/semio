import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const app=await import("./ifc-earlier-property-app-shadow.ts"),session=await import("./ifc-earlier-property-session-shadow.ts"),worker=await import("./ifc-earlier-property-worker-shadow.ts");
app.register();session.register();worker.register();
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const pause=()=>new Promise(r=>setTimeout(r,5));
test("mounted R156 query uses both real retained edition owners",async()=>{
 const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window,g=globalThis as any;
 for(const key of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(g,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
 Object.assign(g,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
 const oldPost=g.postMessage,oldOn=g.onmessage;let current:any,download:Blob|undefined;
 g.postMessage=(data:unknown)=>current?.onmessage?.({data});await import(resolve(proto,"edition-worker.ts"));const handle=g.onmessage;
 class FakeWorker{
  static queries=0;
  onmessage:any=null;onerror:any=null;onmessageerror:any=null;terminated=false;
  postMessage(data:any){
   if(data.kind==="detect-ready"){queueMicrotask(()=>this.onmessage?.({data:{kind:"detect-ready"}}));return;}
   if(data.kind==="detect"){void data.source.text().then((text:string)=>this.onmessage?.({data:{kind:"detected",edition:text.includes("IFC2X3")?"IFC2X3":"IFC4"}}));return;}
   if(data.kind==="properties")FakeWorker.queries++;
   queueMicrotask(()=>{current=this;void handle({data});});
  }
  terminate(){this.terminated=true;}
 }
 Object.defineProperty(g,"Worker",{configurable:true,writable:true,value:FakeWorker});
 URL.createObjectURL=(blob:Blob)=>{download=blob;return "blob:test";};URL.revokeObjectURL=()=>{};win.HTMLAnchorElement.prototype.click=function(){};
 const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);if(!e)throw Error(id);return e as T};
 const wait=async(f:()=>boolean,label:string)=>{for(let i=0;i<400;i++){if(f())return;await pause();}throw Error("timeout "+label+" "+get("status").textContent);};
 const change=(e:HTMLSelectElement,value:string)=>{e.value=value;e.dispatchEvent(new win.Event("change",{bubbles:true}));};
 try{
  change(get<HTMLSelectElement>("language"),"en");(await import(app.path)).activateIfcEditor();
  let expectedQueries=0;
  for(const edition of ["IFC4","IFC2X3"] as const){
   const source=await makeFixture(edition),product=edition==="IFC4"?"30":"17",file=get<HTMLInputElement>("file");
   Object.defineProperty(file,"files",{configurable:true,value:[new File([source],edition+".ifc")]});file.dispatchEvent(new win.Event("change",{bubbles:true}));
   const entity=get<HTMLSelectElement>("entity");await wait(()=>[...entity.options].some(o=>o.value===product)&&!file.disabled,"open "+edition);
   await pause();expect(FakeWorker.queries).toBe(expectedQueries);
   change(entity,product);get<HTMLButtonElement>("inspect-properties").click();
   expectedQueries++;const selector=get<HTMLSelectElement>("property-selector");await wait(()=>[...selector.options].some(o=>o.textContent?.includes("Reference")),"query "+edition);
   expect(selector.selectedOptions[0]!.textContent).toContain("Reference");
   expect(get<HTMLTextAreaElement>("property-value").value).toBe("Reference A");
   expect(get<HTMLTextAreaElement>("property-value").readOnly).toBe(true);
   expect(get<HTMLButtonElement>("property-apply").disabled).toBe(true);
   download=undefined;get<HTMLButtonElement>("export").click();await wait(()=>!!download,"export "+edition);expect(await download!.text()).toBe(source);
   await wait(()=>!file.disabled,"settled "+edition);
  }
 }finally{g.postMessage=oldPost;g.onmessage=oldOn;dom.window.close();}
},15000);
