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
  assert.ok(process.env.IFC_HANDOFF_PACKAGE,"Provide the exact minified package");
  const vectors=(await import("./ifc-edition-property-handoff-cases.json")).default;
  const schema=(await import("./ifc-edition-property-handoff.schema.json")).default;
  const Ajv=(await import("ajv/dist/2020")).default;
  assert.ok(new Ajv({strict:true}).validate(schema,vectors));
  const app=await import(resolve(process.env.IFC_HANDOFF_PACKAGE,"app.js"));
  change(get<HTMLSelectElement>("language"),"en");app.activateIfcEditor();
  const file=get<HTMLInputElement>("file"), entity=get<HTMLSelectElement>("entity"), property=get<HTMLSelectElement>("property-selector");
  const open=async(filename:string)=>{
    const source=await readFile(resolve(import.meta.dirname,"🗑️generated",filename),"utf8");
    Object.defineProperty(file,"files",{configurable:true,value:[new File([source],filename)]});
    file.dispatchEvent(new win.Event("change",{bubbles:true}));
  };
  for(const vector of vectors.cases){
    await open(vector.from);
    await wait(()=>get("edition-title").textContent===vector.edition&&!entity.disabled,"earlier model");
    change(entity,vector.owner);
    get<HTMLButtonElement>("inspect-properties").click();
    await wait(()=>[...property.options].some(o=>o.value===vector.row),"earlier row");
    change(property,vector.row);
    assert.equal(property.value,vector.row);
    await open(vector.to);
    await wait(()=>get("edition-title").textContent==="IFC 4.3"&&
      (/Ready|Could not complete/.test(get("status").textContent??"")),"IFC4.3 result");
    assert.match(get("status").textContent??"",/^Ready/);
    assert.equal(entity.disabled,false);
    assert.equal(property.value,"");
    change(entity,vector.nextOwner);
    get<HTMLButtonElement>("inspect-properties").click();
    await wait(()=>[...property.options].some(o=>o.value===vector.nextRow),"IFC4.3 row");
    change(property,vector.nextRow);
    assert.equal(get<HTMLTextAreaElement>("property-value").value,"Before");
  }
  console.log(JSON.stringify({scenarios:vectors.cases.length,switched:true}));
}finally{clearTimeout(timeout);dom.window.close();}
