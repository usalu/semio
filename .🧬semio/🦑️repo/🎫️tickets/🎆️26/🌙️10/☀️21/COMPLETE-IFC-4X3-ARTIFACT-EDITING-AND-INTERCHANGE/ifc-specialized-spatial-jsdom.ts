import assert from "node:assert/strict";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),proto=resolve(root,"🧪️prototype");
const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
(win.HTMLDialogElement.prototype as any).showModal=function(){this.open=true;};(win.HTMLDialogElement.prototype as any).close=function(){this.open=false;this.dispatchEvent(new win.Event("close"));};
const get=<T extends HTMLElement>(id:string)=>{const x=win.document.getElementById(id);if(!x)throw Error("missing #"+id);return x as T;},change=(x:HTMLSelectElement,v:string)=>{x.value=v;x.dispatchEvent(new win.Event("change",{bubbles:true}));};
const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),8000),wait=async(fn:()=>boolean,label:string)=>{while(!fn()){if(controller.signal.aborted)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try {
  if(process.env.IFC_SPECIALIZED_OVERLAY==="1") (await import("./ifc-specialized-selection-overlay.ts")).register();
  const app=await import(process.env.IFC_SPECIALIZED_PACKAGE ? resolve(process.env.IFC_SPECIALIZED_PACKAGE,"app.js") : resolve(proto,"app.ts"));
  const vectors=(await import("./ifc-specialized-spatial-cases.json")).default;
  const schema=(await import("./ifc-specialized-spatial.schema.json")).default;
  const Ajv=(await import("ajv/dist/2020")).default;
  assert.ok(new Ajv({strict:true}).validate(schema,vectors));
  change(get<HTMLSelectElement>("language"),"en");app.activateIfcEditor();
  const fixture=await readFile(resolve(import.meta.dirname,"🗑️generated/r163-beam-diagnostics.ifc"),"utf8");
  const file=get<HTMLInputElement>("file");
  Object.defineProperty(file,"files",{configurable:true,value:[new File([fixture],"beam.ifc")]});
  file.dispatchEvent(new win.Event("change",{bubbles:true}));
  const entity=get<HTMLSelectElement>("entity"),name=get<HTMLTextAreaElement>("name");
  await wait(()=>[...entity.options].some(o=>o.value==="70"),"open");
  change(entity,"70");
  get<HTMLButtonElement>("spatial-open").click();
  const find=(attr:string,id:string)=>win.document.querySelector<HTMLButtonElement>("button[data-spatial-"+attr+"='"+id+"']");
  await wait(()=>!!find("open","30"),"project tree");
  find("open","30")!.click();
  await wait(()=>!!find("select","24"),"building row");
  const selected=find("select","24")!, dialog=get<HTMLDialogElement>("diagnostic-navigation-confirm");
  const keep=get<HTMLButtonElement>("diagnostic-navigation-keep"), discard=get<HTMLButtonElement>("diagnostic-navigation-discard");
  for(const vector of vectors.cases){
    name.value=vector.draft;
    name.dispatchEvent(new win.Event("input",{bubbles:true}));
    selected.focus();selected.click();
    assert.equal(dialog.open,true,vector.action+" asks for confirmation");
    assert.equal(entity.value,"70");
    assert.equal(find("select","24"),selected);
    assert.equal(win.document.activeElement,keep);
    if(vector.action==="keep")keep.click();
    else if(vector.action==="escape")dialog.dispatchEvent(new win.Event("cancel",{cancelable:true}));
    else {
      if(vector.action==="stale")name.value=vector.result;
      discard.click();
    }
    assert.equal(dialog.open,false);
    assert.equal(entity.value,vector.selection);
    assert.equal(name.value,vector.result);
    assert.equal(win.document.activeElement,vector.selection==="70"?selected:entity,vector.action+" restores the right focus");
  }
  console.log(JSON.stringify({scenarios:vectors.cases.length,focus:true}));
}finally{clearTimeout(timeout);dom.window.close();}
