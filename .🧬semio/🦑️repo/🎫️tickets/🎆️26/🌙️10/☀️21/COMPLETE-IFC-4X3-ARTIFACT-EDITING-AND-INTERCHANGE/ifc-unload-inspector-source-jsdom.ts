import assert from "node:assert/strict";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),proto=resolve(root,"🧪️prototype");
const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
const listeners=new Set<unknown>(),add=win.addEventListener.bind(win),remove=win.removeEventListener.bind(win);win.addEventListener=(type,listener,options)=>{if(type==="beforeunload")listeners.add(listener);add(type,listener,options);};win.removeEventListener=(type,listener,options)=>{if(type==="beforeunload")listeners.delete(listener);remove(type,listener,options);};
for(const key of ["window","document","navigator","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
(win.HTMLDialogElement.prototype as any).showModal=function(){this.open=true;};(win.HTMLDialogElement.prototype as any).close=function(){this.open=false;this.dispatchEvent(new win.Event("close"));};
const get=<T extends HTMLElement>(id:string)=>{const x=win.document.getElementById(id);if(!x)throw Error("missing #"+id);return x as T;},change=(x:HTMLSelectElement,v:string)=>{x.value=v;x.dispatchEvent(new win.Event("change",{bubbles:true}));};
const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),8000),wait=async(fn:()=>boolean,label:string)=>{while(!fn()){if(controller.signal.aborted)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try {
  await (await import("./ifc-unload-inspector-overlay.ts")).register();
  const vectors=(await import("./ifc-unload-inspector-cases.json")).default;
  const schema=(await import("./ifc-unload-inspector.schema.json")).default;
  const Ajv=(await import("ajv/dist/2020")).default;
  assert.ok(new Ajv({strict:true}).validate(schema,vectors));
  const app=await import(resolve(proto,"app.ts"));
  change(get<HTMLSelectElement>("language"),"en");app.activateIfcEditor();
  const file=get<HTMLInputElement>("file"), entity=get<HTMLSelectElement>("entity"), property=get<HTMLSelectElement>("property-selector");
  const unload=()=>{const active=!win.dispatchEvent(new win.Event("beforeunload",{cancelable:true}));assert.equal(listeners.size,active?1:0,"listener tracks protection");return active;};
  const enter=async(node:HTMLInputElement|HTMLTextAreaElement,value:string)=>{
    node.value=value;node.dispatchEvent(new win.Event("input",{bubbles:true}));await Promise.resolve();
  };
  for(const vector of vectors.cases){
    const fixture=await readFile(resolve(import.meta.dirname,"🗑️generated",vector.file),"utf8");
    Object.defineProperty(file,"files",{configurable:true,value:[new File([fixture],vector.file)]});
    file.dispatchEvent(new win.Event("change",{bubbles:true}));
    await wait(()=>get("edition-title").textContent===vector.edition&&!entity.disabled,"model ready");
    assert.equal(unload(),false,"clean model");
    const search=get<HTMLInputElement>("entity-search");search.value="";search.dispatchEvent(new win.Event("input",{bubbles:true}));assert.equal(unload(),false,"search does not arm protection");
    change(entity,vector.owner);
    get<HTMLButtonElement>("inspect-properties").click();
    await wait(()=>[...property.options].some(o=>o.value===vector.row),"property ready");
    change(property,vector.row);
    const value=get<HTMLTextAreaElement>("property-value");
    if(vector.edition!=="IFC 4.3")get<HTMLButtonElement>("earlier-property-check").click();
    await wait(()=>!value.readOnly,"property editable");
    const before=value.value;
    value.value="Unapplied note";value.dispatchEvent(new win.Event("input",{bubbles:true}));assert.equal(unload(),true,"protection arms during dispatch");await Promise.resolve();
    assert.equal(unload(),true,vector.edition+" unapplied inspector input activates protection");
    await enter(value,before);
    assert.equal(unload(),false,vector.edition+" reverting the draft clears protection");
    await enter(value,"Keep across navigation");
    change(property,vector.next);
    get<HTMLButtonElement>("diagnostic-navigation-keep").click();
    assert.equal(unload(),true,vector.edition+" Keep retains protection");
    change(property,vector.next);
    get<HTMLButtonElement>("diagnostic-navigation-discard").click();
    await Promise.resolve();
    assert.equal(unload(),false,vector.edition+" Discard clears protection");
    if(vector.edition==="IFC 4.3"){
      await enter(get<HTMLInputElement>("create-property-name"),"Unapplied authoring");
      assert.equal(unload(),true,"an unapplied authoring form activates protection");
      const form=get<HTMLFormElement>("create-property-form"),input=get<HTMLInputElement>("create-property-name");form.addEventListener("reset",event=>event.preventDefault(),{once:true});form.reset();await Promise.resolve();assert.equal(unload(),true,"cancelled reset preserves draft protection");form.reset();input.value="After reset";input.dispatchEvent(new win.Event("input",{bubbles:true}));await Promise.resolve();assert.equal(unload(),true,"a later same-turn edit survives reset reconciliation");form.reset();await Promise.resolve();assert.equal(unload(),false,"reset returns authoring to a clean state");
    }
  }
  console.log(JSON.stringify({scenarios:vectors.cases.length,cleanDetached:true,dirtyProtected:true}));
}finally{clearTimeout(timeout);dom.window.close();}
